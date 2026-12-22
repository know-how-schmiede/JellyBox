//! Owns the DRM master for the complete menu/video session. Video and UI share the fd.
use drm::{
    buffer::{Buffer, DrmFourcc},
    control::{
        connector, crtc, dumbbuffer::DumbBuffer, framebuffer, plane, Device as ControlDevice,
    },
    Device,
};
use slint::platform::{
    software_renderer::{MinimalSoftwareWindow, PremultipliedRgbaColor, RepaintBufferType},
    Platform, WindowAdapter,
};
use std::{
    fs::{File, OpenOptions},
    io,
    os::fd::{AsFd, AsRawFd, BorrowedFd},
    rc::Rc,
};

struct Card(File);
impl AsFd for Card {
    fn as_fd(&self) -> BorrowedFd<'_> {
        self.0.as_fd()
    }
}
impl Device for Card {}
impl ControlDevice for Card {}
struct RgbaBuffer<'a>(&'a DumbBuffer);
impl drm::buffer::PlanarBuffer for RgbaBuffer<'_> {
    fn size(&self) -> (u32, u32) {
        self.0.size()
    }
    fn format(&self) -> DrmFourcc {
        DrmFourcc::Abgr8888
    }
    fn modifier(&self) -> Option<drm::buffer::DrmModifier> {
        None
    }
    fn pitches(&self) -> [u32; 4] {
        [self.0.pitch(), 0, 0, 0]
    }
    fn handles(&self) -> [Option<drm::buffer::Handle>; 4] {
        [Some(self.0.handle()), None, None, None]
    }
    fn offsets(&self) -> [u32; 4] {
        [0; 4]
    }
}

pub struct Backend(pub Rc<MinimalSoftwareWindow>);
impl Platform for Backend {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, slint::PlatformError> {
        Ok(self.0.clone())
    }
}
pub fn software_window() -> Rc<MinimalSoftwareWindow> {
    MinimalSoftwareWindow::new(RepaintBufferType::ReusedBuffer)
}

pub struct Display {
    card: Card,
    connector: connector::Handle,
    original: crtc::Info,
    ui_plane: plane::Handle,
    pub video_plane: u32,
    background: Option<(DumbBuffer, framebuffer::Handle)>,
    buffers: Vec<(DumbBuffer, framebuffer::Handle)>,
    pixels: Vec<PremultipliedRgbaColor>,
    next: usize,
    pub size: (u32, u32),
    pub holding: bool,
}

fn prop(
    card: &Card,
    plane: plane::Handle,
    name: &str,
) -> io::Result<(drm::control::property::Handle, u64)> {
    let properties = card.get_properties(plane)?;
    let (keys, values) = properties.as_props_and_values();
    for (&key, &value) in keys.iter().zip(values.iter()) {
        if card.get_property(key)?.name().to_bytes() == name.as_bytes() {
            return Ok((key, value));
        }
    }
    Err(io::Error::other(format!("DRM-Eigenschaft {name} fehlt")))
}

impl Display {
    pub fn connector_id(&self) -> u32 {
        self.connector.into()
    }
    pub fn open(connector_id: Option<i32>) -> Result<Self, String> {
        for n in 0..8 {
            let Ok(file) = OpenOptions::new()
                .read(true)
                .write(true)
                .open(format!("/dev/dri/card{n}"))
            else {
                continue;
            };
            let card = Card(file);
            let Ok(resources) = card.resource_handles() else {
                continue;
            };
            for &handle in resources.connectors() {
                let info = card
                    .get_connector(handle, true)
                    .map_err(|e| e.to_string())?;
                if info.state() != connector::State::Connected
                    || connector_id.is_some_and(|id| id as u32 != u32::from(handle))
                {
                    continue;
                }
                return Self::on_connector(card, info)
                    .map_err(|e| format!("Dauerhafte KMS-Ausgabe: {e}"));
            }
        }
        Err("Kein angeschlossener KMS-Bildschirm gefunden".into())
    }
    fn on_connector(card: Card, info: connector::Info) -> io::Result<Self> {
        card.set_client_capability(drm::ClientCapability::UniversalPlanes, true)?;
        let encoder = card.get_encoder(
            info.current_encoder()
                .ok_or_else(|| io::Error::other("Kein aktiver HDMI-Encoder"))?,
        )?;
        let crtc = encoder
            .crtc()
            .ok_or_else(|| io::Error::other("Kein aktiver HDMI-CRTC"))?;
        let original = card.get_crtc(crtc)?;
        let resources = card.resource_handles()?;
        let mut overlays = Vec::new();
        for handle in card.plane_handles()? {
            let plane = card.get_plane(handle)?;
            if resources
                .filter_crtcs(plane.possible_crtcs())
                .contains(&crtc)
                && plane.crtc().is_none()
                && prop(&card, handle, "type")?.1 == 0
                && plane.formats().contains(&(DrmFourcc::Abgr8888 as u32))
                && plane.formats().contains(&u32::from_le_bytes(*b"YU12"))
            {
                overlays.push(handle);
            }
        }
        if overlays.len() < 2 {
            return Err(io::Error::other(
                "Zwei freie Alpha-/Videoebenen erforderlich",
            ));
        }
        let mode = original
            .mode()
            .filter(|m| m.size().0 <= 1920 && m.size().1 <= 1080)
            .or_else(|| {
                info.modes()
                    .iter()
                    .copied()
                    .filter(|m| m.size().0 <= 1920 && m.size().1 <= 1080)
                    .max_by_key(|m| u32::from(m.size().0) * u32::from(m.size().1))
            })
            .ok_or_else(|| io::Error::other("Kein passender Modus bis Full HD"))?;
        let size = (u32::from(mode.size().0), u32::from(mode.size().1));
        let mut display = Self {
            card,
            connector: info.handle(),
            original,
            ui_plane: overlays[1],
            video_plane: overlays[0].into(),
            background: None,
            buffers: Vec::new(),
            pixels: vec![PremultipliedRgbaColor::default(); (size.0 * size.1) as usize],
            next: 0,
            size,
            holding: false,
        };
        let mut black = display
            .card
            .create_dumb_buffer(size, DrmFourcc::Xrgb8888, 32)?;
        display.card.map_dumb_buffer(&mut black)?.as_mut().fill(0);
        let black_fb = display.card.add_framebuffer(&black, 24, 32)?;
        display.background = Some((black, black_fb));
        for _ in 0..2 {
            let buffer = display
                .card
                .create_dumb_buffer(size, DrmFourcc::Abgr8888, 32)?;
            let fb = display
                .card
                .add_planar_framebuffer(&RgbaBuffer(&buffer), drm::control::FbCmd2Flags::empty())?;
            display.buffers.push((buffer, fb));
        }
        for (plane, z) in [(overlays[0], 1), (overlays[1], 2)] {
            let key = prop(&display.card, plane, "zpos")?.0;
            display.card.set_property(plane, key, z)?;
        }
        display.card.set_crtc(
            crtc,
            Some(black_fb),
            (0, 0),
            &[display.connector],
            Some(mode),
        )?;
        eprintln!(
            "JELLYBOX_DISPLAY persistent=true size={}x{} connector={} video_plane={} ui_plane={}",
            size.0,
            size.1,
            u32::from(display.connector),
            display.video_plane,
            u32::from(display.ui_plane)
        );
        Ok(display)
    }
    pub fn fd(&self) -> i32 {
        self.card.0.as_raw_fd()
    }
    pub fn hold_frame(&mut self, frame: &super::still_frame::StillFrame) -> Result<(), String> {
        if frame.size != self.size
            || frame.stride < self.size.0 as usize * 4
            || frame.pixels.len() < frame.stride * self.size.1 as usize
        {
            return Err("Standbild passt nicht zum Bildschirm".into());
        }
        let (buffer, _) = self.background.as_mut().ok_or("Kein Bildhintergrund")?;
        let pitch = buffer.pitch() as usize;
        let mut mapping = self
            .card
            .map_dumb_buffer(buffer)
            .map_err(|e| e.to_string())?;
        for (row, source) in mapping
            .as_mut()
            .chunks_mut(pitch)
            .zip(frame.pixels.chunks(frame.stride))
        {
            row[..self.size.0 as usize * 4].copy_from_slice(&source[..self.size.0 as usize * 4]);
        }
        self.holding = true;
        eprintln!("JELLYBOX_SEEK_FRAME held=true");
        Ok(())
    }
    pub fn release_frame(&mut self) -> Result<(), String> {
        if !self.holding {
            return Ok(());
        }
        let (buffer, _) = self.background.as_mut().ok_or("Kein Bildhintergrund")?;
        self.card
            .map_dumb_buffer(buffer)
            .map_err(|e| e.to_string())?
            .as_mut()
            .fill(0);
        self.holding = false;
        eprintln!("JELLYBOX_SEEK_FRAME held=false");
        Ok(())
    }
    pub fn video_present(&self) -> bool {
        let Some(id) = std::num::NonZeroU32::new(self.video_plane) else {
            return false;
        };
        self.card
            .get_plane(plane::Handle::from(id))
            .is_ok_and(|p| p.framebuffer().is_some())
    }
    pub fn draw(&mut self, window: &MinimalSoftwareWindow) -> Result<(), String> {
        let width = self.size.0 as usize;
        if !window.draw_if_needed(|renderer| {
            renderer.render(&mut self.pixels, width);
        }) {
            return Ok(());
        }
        let (buffer, fb) = &mut self.buffers[self.next];
        let pitch = buffer.pitch() as usize;
        {
            let mut mapping = self
                .card
                .map_dumb_buffer(buffer)
                .map_err(|e| e.to_string())?;
            for (row, pixels) in mapping
                .as_mut()
                .chunks_mut(pitch)
                .zip(self.pixels.chunks(width))
            {
                row[..width * 4].copy_from_slice(bytemuck::cast_slice(pixels));
            }
        }
        self.card
            .set_plane(
                self.ui_plane,
                self.original.handle(),
                Some(*fb),
                0,
                (0, 0, self.size.0, self.size.1),
                (0, 0, self.size.0 << 16, self.size.1 << 16),
            )
            .map_err(|e| e.to_string())?;
        self.next = 1 - self.next;
        Ok(())
    }
}
impl Drop for Display {
    fn drop(&mut self) {
        for plane in [
            self.ui_plane,
            plane::Handle::from(
                std::num::NonZeroU32::new(self.video_plane).expect("nonzero plane"),
            ),
        ] {
            let _ = self.card.set_plane(
                plane,
                self.original.handle(),
                None,
                0,
                (0, 0, 0, 0),
                (0, 0, 0, 0),
            );
        }
        let _ = self.card.set_crtc(
            self.original.handle(),
            self.original.framebuffer(),
            self.original.position(),
            &[self.connector],
            self.original.mode(),
        );
        for (buffer, fb) in self.buffers.drain(..).chain(self.background.take()) {
            let _ = self.card.destroy_framebuffer(fb);
            let _ = self.card.destroy_dumb_buffer(buffer);
        }
    }
}
