use super::keyboard::Keyboard;
use crate::input::Action;
use gst::prelude::*;
use gstreamer as gst;
use std::{
    path::Path,
    time::{Duration, Instant},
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
}

struct NullOnDrop(gst::Pipeline);
impl Drop for NullOnDrop {
    fn drop(&mut self) {
        let _ = self.0.set_state(gst::State::Null);
    }
}

fn element(name: &str) -> Result<gst::Element, String> {
    gst::ElementFactory::make(name)
        .build()
        .map_err(|error| error.to_string())
}

pub fn play(
    video: &Path,
    keyboard_path: Option<&Path>,
    connector: Option<i32>,
    automated: bool,
) -> Result<PlayerReport, String> {
    if !video.is_file() {
        return Err("Die lokale Testdatei fehlt oder ist keine Datei".into());
    }
    gst::init().map_err(|error| error.to_string())?;
    let mut keyboard = Keyboard::open(keyboard_path)?;
    let pipeline = gst::Pipeline::new();
    let _stop = NullOnDrop(pipeline.clone());
    let source = gst::ElementFactory::make("filesrc")
        .property("location", video.to_string_lossy().as_ref())
        .build()
        .map_err(|error| error.to_string())?;
    let demux = element("qtdemux")?;
    let video_queue = element("queue")?;
    let parser = element("h264parse")?;
    let decoder = element("v4l2h264dec")?;
    let kms = gst::ElementFactory::make("kmssink")
        .property("driver-name", "vc4")
        .build()
        .map_err(|error| error.to_string())?;
    if let Some(connector) = connector {
        kms.set_property("connector-id", connector);
    }
    let fps = gst::ElementFactory::make("fpsdisplaysink")
        .property("text-overlay", false)
        .property("silent", true)
        .property("sync", true)
        .property("video-sink", &kms)
        .build()
        .map_err(|error| error.to_string())?;
    let audio_queue = element("queue")?;
    let discard = gst::ElementFactory::make("fakesink")
        .property("sync", true)
        .build()
        .map_err(|error| error.to_string())?;
    pipeline
        .add_many([
            &source,
            &demux,
            &video_queue,
            &parser,
            &decoder,
            &fps,
            &audio_queue,
            &discard,
        ])
        .map_err(|error| error.to_string())?;
    source.link(&demux).map_err(|error| error.to_string())?;
    gst::Element::link_many([&video_queue, &parser, &decoder, &fps])
        .map_err(|error| error.to_string())?;
    audio_queue
        .link(&discard)
        .map_err(|error| error.to_string())?;
    let video_sink = video_queue
        .static_pad("sink")
        .ok_or("Videowarteschlange ohne Eingang")?;
    let audio_sink = audio_queue
        .static_pad("sink")
        .ok_or("Audiowarteschlange ohne Eingang")?;
    demux.connect_pad_added(move |_, pad| {
        let target = match pad.name().as_str() {
            "video_0" => &video_sink,
            "audio_0" => &audio_sink,
            _ => return,
        };
        if !target.is_linked() {
            if let Err(error) = pad.link(target) {
                eprintln!("Player-Pad konnte nicht verbunden werden: {error}");
            }
        }
    });
    pipeline
        .set_state(gst::State::Playing)
        .map_err(|error| error.to_string())?;
    let bus = pipeline.bus().ok_or("Player ohne Ereignisbus")?;
    let start = Instant::now();
    let mut paused = false;
    let mut pauses = 0;
    let mut resumes = 0;
    let mut auto_paused = false;
    let mut auto_resumed = false;
    let completion = 'playing: loop {
        if let Some(message) = bus.timed_pop(gst::ClockTime::from_mseconds(20)) {
            match message.view() {
                gst::MessageView::Eos(..) => break Completion::Ended,
                gst::MessageView::Error(error) => {
                    return Err(format!(
                        "Wiedergabe: {} ({:?})",
                        error.error(),
                        error.debug()
                    ))
                }
                _ => {}
            }
        }
        let mut actions = keyboard.poll()?;
        if automated {
            if !auto_paused && start.elapsed() >= Duration::from_millis(650) {
                actions.push(Action::PlayPause);
                auto_paused = true;
            }
            if auto_paused && !auto_resumed && start.elapsed() >= Duration::from_millis(1050) {
                actions.push(Action::PlayPause);
                auto_resumed = true;
            }
            if start.elapsed() >= Duration::from_millis(2100) {
                actions.push(Action::Back);
            }
        }
        for action in actions {
            match action {
                Action::Back => break 'playing Completion::Stopped,
                Action::PlayPause | Action::Select => {
                    let desired = if paused {
                        gst::State::Playing
                    } else {
                        gst::State::Paused
                    };
                    pipeline
                        .set_state(desired)
                        .map_err(|error| error.to_string())?;
                    let (result, state, _) = pipeline.state(gst::ClockTime::from_seconds(2));
                    result.map_err(|error| error.to_string())?;
                    if state != desired {
                        return Err("Player-Zustandswechsel hat nicht abgeschlossen".into());
                    }
                    paused = !paused;
                    if paused {
                        pauses += 1;
                    } else {
                        resumes += 1;
                    }
                    eprintln!("JELLYBOX_PLAYER state={state:?}");
                }
                _ => {}
            }
        }
    };
    let report = PlayerReport {
        completion,
        rendered: fps.property::<u32>("frames-rendered"),
        dropped: fps.property::<u32>("frames-dropped"),
        pauses,
        resumes,
    };
    pipeline
        .set_state(gst::State::Null)
        .map_err(|error| error.to_string())?;
    let (result, state, _) = pipeline.state(gst::ClockTime::from_seconds(2));
    result.map_err(|error| error.to_string())?;
    if state != gst::State::Null {
        return Err("Player konnte den Bildschirm nicht freigeben".into());
    }
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn missing_video_is_rejected_before_keyboard_or_display_is_opened() {
        let result = play(
            Path::new("/jellybox-nonexistent-test-file.mp4"),
            None,
            None,
            false,
        );
        assert!(result.unwrap_err().contains("Testdatei"));
    }
}
