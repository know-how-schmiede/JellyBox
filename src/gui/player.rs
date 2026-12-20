//! Nonblocking hardware pipeline; the UI continues to draw on its own DRM plane.
use crate::player_controls::seek_target;
use gst::prelude::*;
use gstreamer as gst;
use std::path::Path;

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
}
pub struct Player {
    pipeline: gst::Pipeline,
    fps: gst::Element,
    paused: bool,
    pauses: u32,
    resumes: u32,
    seeks: u32,
}
fn element(name: &str) -> Result<gst::Element, String> {
    gst::ElementFactory::make(name)
        .build()
        .map_err(|e| e.to_string())
}
impl Player {
    pub fn start(video: &Path, fd: i32, plane: u32) -> Result<Self, String> {
        if !video.is_file() {
            return Err("Die lokale Testdatei fehlt oder ist keine Datei".into());
        }
        gst::init().map_err(|e| e.to_string())?;
        let pipeline = gst::Pipeline::new();
        let source = gst::ElementFactory::make("filesrc")
            .property("location", video.to_string_lossy().as_ref())
            .build()
            .map_err(|e| e.to_string())?;
        let demux = element("qtdemux")?;
        let queue = element("queue")?;
        let parser = element("h264parse")?;
        let decoder = element("v4l2h264dec")?;
        let kms = gst::ElementFactory::make("kmssink")
            .property("fd", fd)
            .property("plane-id", plane as i32)
            .property("restore-crtc", false)
            .property("qos", false)
            .property("max-lateness", -1_i64)
            .build()
            .map_err(|e| e.to_string())?;
        let fps = gst::ElementFactory::make("fpsdisplaysink")
            .property("text-overlay", false)
            .property("silent", true)
            .property("sync", true)
            .property("video-sink", &kms)
            .build()
            .map_err(|e| e.to_string())?;
        let audio = element("queue")?;
        let discard = gst::ElementFactory::make("fakesink")
            .property("sync", true)
            .build()
            .map_err(|e| e.to_string())?;
        pipeline
            .add_many([
                &source, &demux, &queue, &parser, &decoder, &fps, &audio, &discard,
            ])
            .map_err(|e| e.to_string())?;
        source.link(&demux).map_err(|e| e.to_string())?;
        gst::Element::link_many([&queue, &parser, &decoder, &fps]).map_err(|e| e.to_string())?;
        audio.link(&discard).map_err(|e| e.to_string())?;
        let video_pad = queue
            .static_pad("sink")
            .ok_or("Videowarteschlange ohne Eingang")?;
        let audio_pad = audio
            .static_pad("sink")
            .ok_or("Audiowarteschlange ohne Eingang")?;
        demux.connect_pad_added(move |_, pad| {
            let target = match pad.name().as_str() {
                "video_0" => &video_pad,
                "audio_0" => &audio_pad,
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
            paused: false,
            pauses: 0,
            resumes: 0,
            seeks: 0,
        };
        player
            .pipeline
            .set_state(gst::State::Playing)
            .map_err(|e| e.to_string())?;
        Ok(player)
    }
    pub fn paused(&self) -> bool {
        self.paused
    }
    pub fn timing(&self) -> (u64, u64) {
        (
            self.pipeline
                .query_position::<gst::ClockTime>()
                .map_or(0, |t| t.seconds()),
            self.pipeline
                .query_duration::<gst::ClockTime>()
                .map_or(0, |t| t.seconds()),
        )
    }
    pub fn poll(&self) -> Result<bool, String> {
        let bus = self.pipeline.bus().ok_or("Player ohne Ereignisbus")?;
        while let Some(message) = bus.pop() {
            match message.view() {
                gst::MessageView::Eos(..) => return Ok(true),
                gst::MessageView::Error(e) => {
                    return Err(format!("Wiedergabe: {} ({:?})", e.error(), e.debug()))
                }
                _ => {}
            }
        }
        Ok(false)
    }
    pub fn toggle(&mut self) -> Result<(), String> {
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
    pub fn seek(&mut self, delta: i64) -> Result<(), String> {
        let (position, duration) = self.timing();
        if duration == 0 {
            return Err("Die Videodauer ist noch nicht verfügbar".into());
        }
        let target = seek_target(position, duration, delta);
        self.pipeline
            .seek_simple(
                gst::SeekFlags::FLUSH | gst::SeekFlags::ACCURATE,
                gst::ClockTime::from_seconds(target),
            )
            .map_err(|e| e.to_string())?;
        self.seeks += 1;
        eprintln!("JELLYBOX_PLAYER seek={target} delta={delta}");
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
    fn missing_video_is_rejected_before_hardware_is_opened() {
        assert!(
            Player::start(Path::new("/jellybox-missing-video.mp4"), -1, 0)
                .err()
                .unwrap()
                .contains("Testdatei")
        );
    }
}
