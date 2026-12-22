//! Nonblocking hardware pipeline; the UI continues to draw on its own DRM plane.
use gst::prelude::*;
use gstreamer as gst;
use gstreamer_video::VideoCropMeta;
use std::{
    path::Path,
    sync::{
        atomic::{AtomicU64, Ordering},
        Arc, Mutex,
    },
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Completion {
    Stopped,
    Ended,
}
#[derive(Debug)]
pub struct PlayerReport {
    pub completion: Completion,
    pub rendered: u32,
    pub dropped: u32,
    pub pauses: u32,
    pub resumes: u32,
    pub seeks: u32,
    pub audio_samples: u64,
    pub buffer_stalls: u32,
}
pub struct Player {
    pipeline: gst::Pipeline,
    fps: gst::Element,
    sink: gst::Element,
    paused: bool,
    pauses: u32,
    resumes: u32,
    seeks: u32,
    audio_samples: Arc<AtomicU64>,
    remote: bool,
    offset: u64,
    duration: u64,
    initial_seek: Option<u64>,
    initial_seek_sent: bool,
    buffering: bool,
    buffer_stalls: u32,
}
fn element(name: &str) -> Result<gst::Element, String> {
    gst::ElementFactory::make(name)
        .build()
        .map_err(|e| e.to_string())
}

fn pixel_aspect(caps: &gst::CapsRef) -> Option<gst::Fraction> {
    caps.structure(0)?
        .get::<gst::Fraction>("pixel-aspect-ratio")
        .ok()
        .filter(|ratio| ratio.numer() > 0 && ratio.denom() > 0)
}

fn corrected_pixel_aspect(caps: &gst::CapsRef, source: Option<gst::Fraction>) -> Option<gst::Caps> {
    let source = source?;
    if pixel_aspect(caps) == Some(source) {
        return None;
    }
    let mut corrected = caps.to_owned();
    corrected
        .make_mut()
        .structure_mut(0)?
        .set("pixel-aspect-ratio", source);
    Some(corrected)
}

fn frame_size(caps: &gst::CapsRef) -> Option<(u32, u32)> {
    let structure = caps.structure(0)?;
    let width = structure.get::<i32>("width").ok()?;
    let height = structure.get::<i32>("height").ok()?;
    (width > 0 && height > 0).then_some((width as u32, height as u32))
}

fn preserve_crop(buffer: &mut gst::Buffer, size: Option<(u32, u32)>) {
    if buffer.meta::<VideoCropMeta>().is_some() {
        return;
    }
    if let Some((width, height)) = size {
        // kmssink 1.26 otherwise uses DAR-adjusted dimensions as source pixels.
        // Retain the pool buffer if writable metadata requires a shallow copy.
        let parent = buffer.get_mut().is_none().then(|| buffer.clone());
        let frame = buffer.make_mut();
        if let Some(parent) = parent {
            gst::ParentBufferMeta::add(frame, &parent);
        }
        VideoCropMeta::add(frame, (0, 0, width, height));
    }
}

// Some V4L2 drivers replace the stream's sample aspect ratio with 1:1.
// Repair metadata only; keep pixel memory, existing crops and DMABuf features.
fn preserve_pixel_aspect(parser: &gst::Element, decoder: &gst::Element) -> Result<(), String> {
    let source = Arc::new(Mutex::new(None));
    let parsed = source.clone();
    parser
        .static_pad("src")
        .ok_or("H.264-Parser ohne Ausgang")?
        .add_probe(gst::PadProbeType::EVENT_DOWNSTREAM, move |_, info| {
            if let Some(gst::PadProbeData::Event(event)) = &info.data {
                if let gst::EventView::Caps(event) = event.view() {
                    if let Ok(mut ratio) = parsed.lock() {
                        *ratio = pixel_aspect(event.caps());
                    }
                }
            }
            gst::PadProbeReturn::Ok
        });
    let dimensions = Mutex::new(None);
    decoder
        .static_pad("src")
        .ok_or("Videodecoder ohne Ausgang")?
        .add_probe(
            gst::PadProbeType::EVENT_DOWNSTREAM | gst::PadProbeType::BUFFER,
            move |_, info| {
                if let Some(gst::PadProbeData::Event(event)) = &info.data {
                    if let gst::EventView::Caps(caps_event) = event.view() {
                        if let Ok(mut size) = dimensions.lock() {
                            *size = frame_size(caps_event.caps());
                        }
                        let ratio = source.lock().ok().and_then(|ratio| *ratio);
                        if let Some(caps) = corrected_pixel_aspect(caps_event.caps(), ratio) {
                            let ratio = pixel_aspect(&caps).expect("corrected aspect ratio");
                            let replacement = gst::event::Caps::builder(&caps)
                                .seqnum(event.seqnum())
                                .build();
                            info.data = Some(gst::PadProbeData::Event(replacement));
                            eprintln!(
                                "JELLYBOX_VIDEO_ASPECT restored=true pixel_aspect={}/{}",
                                ratio.numer(),
                                ratio.denom()
                            );
                        }
                    }
                }
                if let Some(gst::PadProbeData::Buffer(buffer)) = &mut info.data {
                    let size = dimensions.lock().ok().and_then(|size| *size);
                    preserve_crop(buffer, size);
                }
                gst::PadProbeReturn::Ok
            },
        );
    Ok(())
}
impl Player {
    pub fn start(
        video: &Path,
        fd: i32,
        plane: u32,
        audio_device: Option<&str>,
    ) -> Result<Self, String> {
        if !video.is_file() {
            return Err("Die lokale Testdatei fehlt oder ist keine Datei".into());
        }
        Self::build(Some(video), None, fd, plane, audio_device, false)
    }
    pub fn stream(
        plan: &crate::jellyfin::Playback,
        fd: i32,
        plane: u32,
        audio_device: Option<&str>,
    ) -> Result<Self, String> {
        Self::build(None, Some(plan), fd, plane, audio_device, false)
    }
    fn build(
        video: Option<&Path>,
        remote: Option<&crate::jellyfin::Playback>,
        fd: i32,
        plane: u32,
        audio_device: Option<&str>,
        headless: bool,
    ) -> Result<Self, String> {
        gst::init().map_err(|e| e.to_string())?;
        let pipeline = gst::Pipeline::new();
        let source = if let Some(plan) = remote {
            // Old soup versions forward custom headers across redirects. Refuse all redirects.
            gst::log::set_active(false);
            let headers = gst::Structure::builder("headers")
                .field("Authorization", plan.authorization.as_str())
                .build();
            gst::ElementFactory::make("souphttpsrc")
                .property("location", plan.uri.as_str())
                .property("extra-headers", headers)
                .property("automatic-redirect", false)
                .property("ssl-strict", true)
                .property_from_str("http-log-level", "none")
                .property("proxy", "")
                .property("timeout", 15_u32)
                .property("retries", 2_i32)
                .property("user-agent", format!("JellyBox/{}", crate::VERSION))
                .build()
                .map_err(|_| "Netzwerkquelle konnte nicht gestartet werden")?
        } else {
            gst::ElementFactory::make("filesrc")
                .property(
                    "location",
                    video.ok_or("Testdatei fehlt")?.to_string_lossy().as_ref(),
                )
                .build()
                .map_err(|e| e.to_string())?
        };
        let demux = element(if remote.is_some_and(|p| p.transport_stream) {
            "tsdemux"
        } else {
            "qtdemux"
        })?;
        // Keep HTTP and demux on one streaming thread: soup 1.26 races HEAD/GET
        // when an upstream queue asks about duration before response headers arrive.
        let queue = if remote.is_some() {
            gst::ElementFactory::make("queue2")
                .property("max-size-bytes", 4_194_304_u32)
                .property("max-size-buffers", 0_u32)
                .property("max-size-time", 8_000_000_000_u64)
                .property("use-buffering", true)
                .property("low-watermark", 0.05_f64)
                .property("high-watermark", 0.25_f64)
                .build()
                .map_err(|e| e.to_string())?
        } else {
            element("queue")?
        };
        let parser = element("h264parse")?;
        let decoder = element("v4l2h264dec")?;
        preserve_pixel_aspect(&parser, &decoder)?;
        let kms = if headless {
            gst::ElementFactory::make("fakesink")
                .property("enable-last-sample", true)
                .property("sync", true)
                .build()
                .map_err(|e| e.to_string())?
        } else {
            gst::ElementFactory::make("kmssink")
                .property("enable-last-sample", true)
                .property("fd", fd)
                .property("plane-id", plane as i32)
                .property("restore-crtc", false)
                .property("qos", false)
                .property("max-lateness", -1_i64)
                .build()
                .map_err(|e| e.to_string())?
        };
        let fps = gst::ElementFactory::make("fpsdisplaysink")
            .property("text-overlay", false)
            .property("silent", true)
            .property("sync", true)
            .property("video-sink", &kms)
            .build()
            .map_err(|e| e.to_string())?;
        let audio = element("queue")?;
        if remote.is_some() {
            audio.set_property("max-size-bytes", 1_048_576_u32);
            audio.set_property("max-size-buffers", 0_u32);
            audio.set_property("max-size-time", 8_000_000_000_u64);
        }
        let audio_samples = Arc::new(AtomicU64::new(0));
        let mut audio_chain = vec![audio.clone()];
        if let Some(device) = audio_device {
            audio_chain.extend([
                element("aacparse")?,
                element("avdec_aac")?,
                element("audioconvert")?,
                element("audioresample")?,
            ]);
            let caps = gst::Caps::builder("audio/x-raw")
                .field("format", "S16LE")
                .field("layout", "interleaved")
                .field("rate", 48_000_i32)
                .field("channels", 2_i32)
                .build();
            audio_chain.push(
                gst::ElementFactory::make("capsfilter")
                    .property("caps", &caps)
                    .build()
                    .map_err(|e| e.to_string())?,
            );
            let sink = gst::ElementFactory::make("alsasink")
                .property("device", device)
                .property("sync", true)
                .build()
                .map_err(|e| e.to_string())?;
            let samples = audio_samples.clone();
            sink.static_pad("sink")
                .ok_or("Audioausgang ohne Eingang")?
                .add_probe(gst::PadProbeType::BUFFER, move |_, info| {
                    if let Some(buffer) = info.buffer() {
                        samples.fetch_add((buffer.size() / 4) as u64, Ordering::Relaxed);
                    }
                    gst::PadProbeReturn::Ok
                });
            audio_chain.push(sink);
            eprintln!("JELLYBOX_AUDIO device={device} format=S16LE rate=48000 channels=2");
        } else {
            audio_chain.push(
                gst::ElementFactory::make("fakesink")
                    .property("sync", true)
                    .build()
                    .map_err(|e| e.to_string())?,
            );
            eprintln!("JELLYBOX_AUDIO disabled=no_stereo_hdmi_receiver");
        }
        pipeline
            .add_many([&source, &demux, &queue, &parser, &decoder, &fps])
            .map_err(|e| e.to_string())?;
        pipeline.add_many(&audio_chain).map_err(|e| e.to_string())?;
        source.link(&demux).map_err(|e| e.to_string())?;
        gst::Element::link_many([&queue, &parser, &decoder, &fps]).map_err(|e| e.to_string())?;
        gst::Element::link_many(&audio_chain).map_err(|e| e.to_string())?;
        let video_pad = queue
            .static_pad("sink")
            .ok_or("Videowarteschlange ohne Eingang")?;
        let audio_pad = audio
            .static_pad("sink")
            .ok_or("Audiowarteschlange ohne Eingang")?;
        demux.connect_pad_added(move |_, pad| {
            let caps = pad.current_caps().unwrap_or_else(|| pad.query_caps(None));
            let Some(structure) = caps.structure(0) else {
                return;
            };
            let target = match structure.name().as_str() {
                "video/x-h264" => &video_pad,
                "audio/mpeg" => &audio_pad,
                _ => return,
            };
            if !target.is_linked() {
                if let Err(e) = pad.link(target) {
                    eprintln!("Player-Pad: {e}");
                }
            }
        });
        let player = Self {
            pipeline,
            fps,
            sink: kms,
            paused: remote.is_some_and(|p| p.paused),
            pauses: 0,
            resumes: 0,
            seeks: 0,
            audio_samples,
            remote: remote.is_some(),
            offset: remote
                .filter(|p| p.transport_stream)
                .map_or(0, |p| p.start_seconds),
            duration: remote.map_or(0, |p| p.duration_seconds),
            initial_seek: remote
                .filter(|p| !p.transport_stream && p.start_seconds > 0)
                .map(|p| p.start_seconds),
            buffering: false,
            initial_seek_sent: false,
            buffer_stalls: 0,
        };
        if player.initial_seek.is_some()
            && player.sink.find_property("show-preroll-frame").is_some()
        {
            player.sink.set_property("show-preroll-frame", false);
        }
        player
            .pipeline
            .set_state(if player.paused || player.initial_seek.is_some() {
                gst::State::Paused
            } else {
                gst::State::Playing
            })
            .map_err(|e| e.to_string())?;
        Ok(player)
    }
    pub fn paused(&self) -> bool {
        self.paused
    }
    pub fn picture_count(&self) -> u32 {
        self.fps.property("frames-rendered")
    }
    pub fn picture_after(&self, count: u32, target: Option<u64>) -> bool {
        if self.initial_seek.is_some() || self.picture_count() <= count {
            return false;
        }
        if self.remote || target.is_none() {
            return true;
        }
        self.sink
            .property::<Option<gst::Sample>>("last-sample")
            .and_then(|sample| sample.buffer().and_then(|buffer| buffer.pts()))
            .is_some_and(|time| time.seconds().abs_diff(target.unwrap_or(0)) <= 1)
    }
    pub fn snapshot(&self, size: (u32, u32)) -> Result<super::still_frame::StillFrame, String> {
        let sample = self
            .sink
            .property::<Option<gst::Sample>>("last-sample")
            .ok_or("Noch kein Videobild verfügbar")?;
        super::still_frame::capture(&sample, size)
    }
    pub fn hold(&mut self) -> Result<(), String> {
        self.restore_pause(true)
    }
    pub fn restore_pause(&mut self, paused: bool) -> Result<(), String> {
        self.pipeline
            .set_state(if paused || self.buffering || self.initial_seek.is_some() {
                gst::State::Paused
            } else {
                gst::State::Playing
            })
            .map_err(|_| "Videobild konnte nicht angehalten werden")?;
        self.paused = paused;
        Ok(())
    }
    pub fn timing(&self) -> (u64, u64) {
        (
            self.initial_seek.unwrap_or_else(|| {
                self.pipeline
                    .query_position::<gst::ClockTime>()
                    .map_or(0, |t| t.seconds())
                    .saturating_add(self.offset)
            }),
            self.pipeline
                .query_duration::<gst::ClockTime>()
                .map_or(self.duration, |t| t.seconds())
                .max(self.duration),
        )
    }
    pub fn poll(&mut self) -> Result<bool, String> {
        let bus = self.pipeline.bus().ok_or("Player ohne Ereignisbus")?;
        while let Some(message) = bus.pop() {
            match message.view() {
                gst::MessageView::Eos(..) => return Ok(true),
                gst::MessageView::Error(e) => {
                    if self.remote {
                        return Err(
                            "Stream unterbrochen. Netzwerk, Server und Medienformat prüfen.".into(),
                        );
                    }
                    return Err(format!("Wiedergabe: {} ({:?})", e.error(), e.debug()));
                }
                gst::MessageView::Buffering(message) if self.remote => {
                    if message.percent() < 100
                        && !self.buffering
                        && self.fps.property::<u32>("frames-rendered") > 0
                    {
                        self.buffer_stalls += 1;
                    }
                    self.buffering = message.percent() < 100;
                    self.pipeline
                        .set_state(
                            if self.paused || self.buffering || self.initial_seek.is_some() {
                                gst::State::Paused
                            } else {
                                gst::State::Playing
                            },
                        )
                        .map_err(|_| "Pufferzustand konnte nicht geändert werden")?;
                }
                gst::MessageView::AsyncDone(_) => {
                    if let Some(position) = self.initial_seek {
                        if self.initial_seek_sent {
                            self.initial_seek = None;
                            self.pipeline
                                .set_state(
                                    if self.paused || self.buffering || self.initial_seek.is_some()
                                    {
                                        gst::State::Paused
                                    } else {
                                        gst::State::Playing
                                    },
                                )
                                .map_err(|_| "Videostart nach Sprung fehlgeschlagen")?;
                            continue;
                        }
                        self.initial_seek_sent = true;
                        if self.sink.find_property("show-preroll-frame").is_some() {
                            self.sink.set_property("show-preroll-frame", true);
                        }
                        self.pipeline
                            .seek_simple(
                                gst::SeekFlags::FLUSH | gst::SeekFlags::ACCURATE,
                                gst::ClockTime::from_seconds(position),
                            )
                            .map_err(|_| {
                                "Fortsetzen an der gespeicherten Position fehlgeschlagen"
                            })?;
                    }
                }
                _ => {}
            }
        }
        Ok(false)
    }
    pub fn toggle(&mut self) -> Result<(), String> {
        if self.remote {
            self.paused = !self.paused;
            self.pipeline
                .set_state(
                    if self.paused || self.buffering || self.initial_seek.is_some() {
                        gst::State::Paused
                    } else {
                        gst::State::Playing
                    },
                )
                .map_err(|_| "Pause/Fortsetzen fehlgeschlagen")?;
            if self.paused {
                self.pauses += 1;
            } else {
                self.resumes += 1;
            }
            return Ok(());
        }
        let desired = if self.paused {
            gst::State::Playing
        } else {
            gst::State::Paused
        };
        self.pipeline
            .set_state(desired)
            .map_err(|e| e.to_string())?;
        let (result, state, _) = self.pipeline.state(gst::ClockTime::from_seconds(2));
        result.map_err(|e| e.to_string())?;
        if state != desired {
            return Err("Player-Zustandswechsel hat nicht abgeschlossen".into());
        }
        self.paused = !self.paused;
        if self.paused {
            self.pauses += 1;
        } else {
            self.resumes += 1;
        }
        eprintln!("JELLYBOX_PLAYER state={state:?}");
        Ok(())
    }
    pub fn seek_to(&mut self, target: u64) -> Result<(), String> {
        let (_, duration) = self.timing();
        if duration == 0 {
            return Err("Die Videodauer ist noch nicht verfügbar".into());
        }
        let target = target.min(duration.saturating_sub(1));
        self.pipeline
            .seek_simple(
                gst::SeekFlags::FLUSH | gst::SeekFlags::ACCURATE,
                gst::ClockTime::from_seconds(target),
            )
            .map_err(|e| e.to_string())?;
        self.seeks += 1;
        eprintln!("JELLYBOX_PLAYER seek={target}");
        Ok(())
    }
    pub fn finish(self, completion: Completion) -> Result<PlayerReport, String> {
        let report = PlayerReport {
            completion,
            rendered: self.fps.property("frames-rendered"),
            dropped: self.fps.property("frames-dropped"),
            pauses: self.pauses,
            resumes: self.resumes,
            seeks: self.seeks,
            audio_samples: self.audio_samples.load(Ordering::Relaxed),
            buffer_stalls: self.buffer_stalls,
        };
        self.pipeline
            .set_state(gst::State::Null)
            .map_err(|e| e.to_string())?;
        let (result, state, _) = self.pipeline.state(gst::ClockTime::from_seconds(2));
        result.map_err(|e| e.to_string())?;
        if state != gst::State::Null {
            return Err("Player konnte den Bildschirm nicht freigeben".into());
        }
        Ok(report)
    }
}
impl Drop for Player {
    fn drop(&mut self) {
        let _ = self.pipeline.set_state(gst::State::Null);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn anamorphic_aspect_is_restored_without_changing_dmabuf_caps() {
        gst::init().unwrap();
        let decoded = gst::Caps::builder("video/x-raw")
            .features(["memory:DMABuf"])
            .field("format", "DMA_DRM")
            .field("drm-format", "YU12")
            .field("width", 720_i32)
            .field("height", 576_i32)
            .field("pixel-aspect-ratio", gst::Fraction::new(1, 1))
            .build();
        for (num, den) in [(16, 15), (64, 45)] {
            let source = gst::Fraction::new(num, den);
            let repaired = corrected_pixel_aspect(&decoded, Some(source)).unwrap();
            assert_eq!(pixel_aspect(&repaired), Some(source));
            assert_eq!(
                repaired.features(0).unwrap().to_string(),
                decoded.features(0).unwrap().to_string()
            );
            let info = repaired.structure(0).unwrap();
            assert_eq!(info.get::<i32>("width").unwrap(), 720);
            assert_eq!(info.get::<i32>("height").unwrap(), 576);
            assert_eq!(info.get::<String>("drm-format").unwrap(), "YU12");
            assert!(corrected_pixel_aspect(&repaired, Some(source)).is_none());
        }
        assert_eq!(pixel_aspect(&decoded), Some(gst::Fraction::new(1, 1)));
    }
    #[test]
    fn absent_or_invalid_source_aspect_does_not_replace_decoder_metadata() {
        gst::init().unwrap();
        for source in [
            gst::Caps::builder("video/x-h264").build(),
            gst::Caps::builder("video/x-h264")
                .field("pixel-aspect-ratio", gst::Fraction::new(0, 1))
                .build(),
            gst::Caps::builder("video/x-h264")
                .field("pixel-aspect-ratio", "invalid")
                .build(),
        ] {
            let decoded = gst::Caps::builder("video/x-raw")
                .field("pixel-aspect-ratio", gst::Fraction::new(16, 15))
                .build();
            assert!(pixel_aspect(&source).is_none());
            assert!(corrected_pixel_aspect(&decoded, pixel_aspect(&source)).is_none());
        }
    }
    #[test]
    fn missing_crop_is_added_without_copying_shared_pixel_memory() {
        gst::init().unwrap();
        let original = gst::Buffer::with_size(32 * 16).unwrap();
        let memory = original.peek_memory(0).as_ptr();
        let mut frame = original.clone();
        preserve_crop(&mut frame, Some((32, 16)));
        assert_eq!(frame.peek_memory(0).as_ptr(), memory);
        assert!(original.meta::<VideoCropMeta>().is_none());
        assert!(frame.meta::<gst::ParentBufferMeta>().is_some());
        assert_eq!(
            frame.meta::<VideoCropMeta>().unwrap().rect(),
            (0, 0, 32, 16)
        );
    }
    #[test]
    fn existing_crop_is_not_overwritten_and_unknown_dimensions_do_not_guess() {
        gst::init().unwrap();
        let mut frame = gst::Buffer::new();
        preserve_crop(&mut frame, None);
        assert!(frame.meta::<VideoCropMeta>().is_none());
        VideoCropMeta::add(frame.make_mut(), (8, 4, 300, 200));
        preserve_crop(&mut frame, Some((320, 240)));
        assert_eq!(
            frame.meta::<VideoCropMeta>().unwrap().rect(),
            (8, 4, 300, 200)
        );
    }
    #[test]
    #[ignore = "requires explicitly selected real media and the confirmed development Pi"]
    fn real_jellyfin_http_hardware_decode() {
        use crate::jellyfin::{Client, Store};
        use std::{
            thread,
            time::{Duration, Instant},
        };
        let session = Store::new(
            std::env::var_os("JELLYBOX_TEST_SESSION")
                .expect("private session path")
                .into(),
        )
        .load()
        .unwrap()
        .unwrap();
        let client = Client::new(&session.server, &session.device_id).unwrap();
        let item = client
            .item(
                &session,
                &std::env::var("JELLYBOX_TEST_ITEM").expect("selected test item"),
            )
            .unwrap();
        let plan = client.playback(&session, &item, 0).unwrap();
        let expected = std::env::var("JELLYBOX_TEST_TRANSPORT").unwrap();
        assert_eq!(plan.transport_stream, expected == "ts");
        let cpu_ticks = || {
            let stat = std::fs::read_to_string("/proc/self/stat").unwrap();
            let fields: Vec<_> = stat
                .rsplit_once(')')
                .unwrap()
                .1
                .split_whitespace()
                .collect();
            fields[11].parse::<u64>().unwrap() + fields[12].parse::<u64>().unwrap()
        };
        let before_cpu = cpu_ticks();
        let mut player = Player::build(None, Some(&plan), -1, 0, None, true).unwrap();
        let start = Instant::now();
        let mut first = None;
        let mut paused = false;
        let mut resumed = false;
        while start.elapsed() < Duration::from_secs(30) {
            assert!(!player.poll().unwrap(), "unexpected early end");
            let frames = player.fps.property::<u32>("frames-rendered");
            if frames > 0 && first.is_none() {
                first = Some(start.elapsed());
            }
            if frames >= 40 && !paused {
                player.toggle().unwrap();
                paused = true;
                thread::sleep(Duration::from_millis(300));
                player.toggle().unwrap();
                resumed = true;
            }
            if frames >= 160 {
                break;
            }
            thread::sleep(Duration::from_millis(20));
        }
        let report = player.finish(Completion::Stopped).unwrap();
        let tick_rate = String::from_utf8(
            std::process::Command::new("getconf")
                .arg("CLK_TCK")
                .output()
                .unwrap()
                .stdout,
        )
        .unwrap()
        .trim()
        .parse::<f64>()
        .unwrap();
        let cpu =
            100.0 * (cpu_ticks() - before_cpu) as f64 / tick_rate / start.elapsed().as_secs_f64();
        let status = std::fs::read_to_string("/proc/self/status").unwrap();
        let rss = status
            .lines()
            .find(|line| line.starts_with("VmHWM:"))
            .unwrap()
            .split_whitespace()
            .nth(1)
            .unwrap();
        eprintln!("JELLYBOX_HTTP_TEST transport={} first_frame_ms={} rendered={} dropped={} pauses={} resumes={} buffer_stalls={} cpu_percent={:.1} peak_rss_kib={}",expected,first.map_or(u128::MAX,|v|v.as_millis()),report.rendered,report.dropped,report.pauses,report.resumes,report.buffer_stalls,cpu,rss);
        assert!(report.rendered >= 160);
        assert_eq!(report.dropped, 0);
        assert!(paused && resumed);
        // PlaybackInfo and raw stream reads never mark an item watched. Stop only the encoder.
        if plan.transport_stream {
            client.stop_encoding(&session, &plan).unwrap();
        }
        let target = (plan.duration_seconds / 3).clamp(3, 30);
        let resumed_plan = client.playback(&session, &item, target).unwrap();
        let mut resumed_player =
            Player::build(None, Some(&resumed_plan), -1, 0, None, true).unwrap();
        let deadline = Instant::now() + Duration::from_secs(30);
        while resumed_player.fps.property::<u32>("frames-rendered") < 80
            && Instant::now() < deadline
        {
            assert!(!resumed_player.poll().unwrap());
            thread::sleep(Duration::from_millis(20));
        }
        let position = resumed_player.timing().0;
        let resumed_report = resumed_player.finish(Completion::Stopped).unwrap();
        if resumed_plan.transport_stream {
            client.stop_encoding(&session, &resumed_plan).unwrap();
        }
        eprintln!(
            "JELLYBOX_HTTP_RESUME transport={} target={} position={} rendered={} dropped={}",
            expected, target, position, resumed_report.rendered, resumed_report.dropped
        );
        assert!(resumed_report.rendered >= 80);
        assert!(position >= target);
        assert!(position <= target + 10);
    }
    #[test]
    fn missing_video_is_rejected_before_hardware_is_opened() {
        assert!(
            Player::start(Path::new("/jellybox-missing-video.mp4"), -1, 0, None)
                .err()
                .unwrap()
                .contains("Testdatei")
        );
    }
}
