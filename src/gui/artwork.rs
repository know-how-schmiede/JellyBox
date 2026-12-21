//! One cancellable image worker; bounded encoded bytes, decoded dimensions and LRU memory.
use crate::jellyfin::{Artwork as Request, Client, Store};
use std::{
    collections::VecDeque,
    io::Cursor,
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc, Arc,
    },
    thread::{self, JoinHandle},
    time::Duration,
};
const CACHE_BYTES: usize = 32 * 1024 * 1024;
struct Decoded {
    width: u32,
    height: u32,
    rgba: Vec<u8>,
}
fn decode(bytes: &[u8]) -> Option<Decoded> {
    let mut decoder = png::Decoder::new_with_limits(
        Cursor::new(bytes),
        png::Limits {
            bytes: 4 * 1024 * 1024,
        },
    );
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder.read_info().ok()?;
    let (width, height) = (reader.info().width, reader.info().height);
    if width == 0 || height == 0 || width > 512 || height > 768 {
        return None;
    }
    let size = reader.output_buffer_size()?;
    if size > 4 * 1024 * 1024 {
        return None;
    }
    let mut output = vec![0; size];
    let info = reader.next_frame(&mut output).ok()?;
    let channels = match info.color_type {
        png::ColorType::Rgba => 4,
        png::ColorType::Rgb => 3,
        png::ColorType::Grayscale => 1,
        png::ColorType::GrayscaleAlpha => 2,
        _ => return None,
    };
    let mut rgba = Vec::with_capacity((width * height * 4) as usize);
    for pixel in output[..info.buffer_size()].chunks_exact(channels) {
        match channels {
            4 => rgba.extend_from_slice(pixel),
            3 => rgba.extend_from_slice(&[pixel[0], pixel[1], pixel[2], 255]),
            2 => rgba.extend_from_slice(&[pixel[0], pixel[0], pixel[0], pixel[1]]),
            _ => rgba.extend_from_slice(&[pixel[0], pixel[0], pixel[0], 255]),
        }
    }
    if rgba.len() != (width * height * 4) as usize {
        return None;
    }
    Some(Decoded {
        width,
        height,
        rgba,
    })
}
struct Job {
    cancel: Arc<AtomicBool>,
    handle: JoinHandle<()>,
    receiver: mpsc::Receiver<(String, Option<Decoded>)>,
}
pub struct Artwork {
    job: Option<Job>,
    pending: Option<(Store, Vec<Request>)>,
    wanted: Vec<String>,
    cache: VecDeque<(String, slint::Image, usize)>,
    failed: VecDeque<String>,
    bytes: usize,
}
impl Artwork {
    #[cfg(test)]
    pub fn seed(&mut self, request: &Request, image: slint::Image) {
        let size = (image.size().width * image.size().height * 4) as usize;
        self.bytes += size;
        self.cache.push_back((request.key(), image, size));
    }
    pub fn new() -> Self {
        Self {
            job: None,
            pending: None,
            wanted: vec![],
            cache: VecDeque::new(),
            failed: VecDeque::new(),
            bytes: 0,
        }
    }
    pub fn clear(&mut self) {
        if let Some(job) = &self.job {
            job.cancel.store(true, Ordering::Relaxed);
        }
        self.pending = None;
        self.wanted.clear();
        self.cache.clear();
        self.failed.clear();
        self.bytes = 0;
    }
    pub fn image(&self, key: &str) -> slint::Image {
        self.cache
            .iter()
            .find(|v| v.0 == key)
            .map(|v| v.1.clone())
            .unwrap_or_default()
    }
    pub fn request(&mut self, store: Store, requests: Vec<Request>) {
        let wanted: Vec<_> = requests.iter().map(Request::key).collect();
        if self.wanted == wanted {
            return;
        }
        self.wanted = wanted;
        for key in &self.wanted {
            if let Some(index) = self.cache.iter().position(|v| &v.0 == key) {
                let value = self.cache.remove(index).unwrap();
                self.cache.push_back(value);
            }
        }
        if let Some(job) = &self.job {
            job.cancel.store(true, Ordering::Relaxed);
        }
        self.pending = Some((store, requests));
        self.start_pending();
    }
    fn start_pending(&mut self) {
        if self.job.is_some() {
            return;
        }
        let Some((store, mut requests)) = self.pending.take() else {
            return;
        };
        requests.retain(|v| {
            !self.cache.iter().any(|c| c.0 == v.key()) && !self.failed.contains(&v.key())
        });
        if requests.is_empty() {
            return;
        }
        let cancel = Arc::new(AtomicBool::new(false));
        let cancelled = cancel.clone();
        let (sender, receiver) = mpsc::sync_channel(2);
        let handle = thread::spawn(move || {
            let Some(session) = store.load().ok().flatten() else {
                return;
            };
            let Ok(client) = Client::new(&session.server, &session.device_id) else {
                return;
            };
            for image in requests {
                if cancelled.load(Ordering::Relaxed) {
                    break;
                }
                let result = client
                    .artwork(&session, &image)
                    .ok()
                    .and_then(|bytes| decode(&bytes));
                let mut value = (image.key(), result);
                loop {
                    if cancelled.load(Ordering::Relaxed) {
                        return;
                    }
                    match sender.try_send(value) {
                        Ok(()) => break,
                        Err(mpsc::TrySendError::Full(v)) => {
                            value = v;
                            thread::sleep(Duration::from_millis(10));
                        }
                        Err(_) => return,
                    }
                }
            }
        });
        self.job = Some(Job {
            cancel,
            handle,
            receiver,
        });
    }
    pub fn poll(&mut self) -> bool {
        let mut dirty = false;
        if let Some(job) = &self.job {
            let valid = !job.cancel.load(Ordering::Relaxed);
            for (key, image) in job.receiver.try_iter() {
                if !valid || !self.wanted.contains(&key) {
                    continue;
                }
                if let Some(image) = image {
                    let size = image.rgba.len();
                    let pixels = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(
                        &image.rgba,
                        image.width,
                        image.height,
                    );
                    self.cache
                        .push_back((key, slint::Image::from_rgba8(pixels), size));
                    self.bytes += size;
                    while self.bytes > CACHE_BYTES || self.cache.len() > 64 {
                        if let Some(value) = self.cache.pop_front() {
                            self.bytes -= value.2;
                        }
                    }
                } else {
                    self.failed.push_back(key);
                    if self.failed.len() > 128 {
                        self.failed.pop_front();
                    }
                }
                dirty = true;
            }
            if job.handle.is_finished() {
                if let Some(job) = self.job.take() {
                    let _ = job.handle.join();
                }
                eprintln!(
                    "JELLYBOX_ARTWORK cached={} bytes={}",
                    self.cache.len(),
                    self.bytes
                );
                self.start_pending();
            }
        } else {
            self.start_pending();
        }
        dirty
    }
}
impl Drop for Artwork {
    fn drop(&mut self) {
        if let Some(job) = self.job.take() {
            job.cancel.store(true, Ordering::Relaxed);
            let _ = job.handle.join();
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn malformed_and_oversized_images_are_rejected_before_pixel_allocation() {
        assert!(decode(b"not a PNG").is_none());
        let mut bytes = Vec::new();
        {
            let mut encoder = png::Encoder::new(&mut bytes, 1024, 1);
            encoder.set_color(png::ColorType::Rgb);
            let mut writer = encoder.write_header().unwrap();
            writer.write_image_data(&vec![0; 3072]).unwrap();
        }
        assert!(decode(&bytes).is_none());
        let mut bytes = Vec::new();
        {
            let mut encoder = png::Encoder::new(&mut bytes, 1, 1);
            encoder.set_color(png::ColorType::Rgb);
            let mut writer = encoder.write_header().unwrap();
            writer.write_image_data(&[12, 34, 56]).unwrap();
        }
        let image = decode(&bytes).unwrap();
        assert_eq!(image.rgba, [12, 34, 56, 255]);
    }
}
