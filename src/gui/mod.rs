//! A single persistent display owns menu, transparent player controls and KMS video.
mod artwork;
mod audio;
mod cec;
mod cec_observer;
mod display;
mod editor;
mod home;
mod host;
mod jellyfin;
mod keyboard;
mod player;
mod preferences;
mod server_settings;
mod still_frame;
mod system_info;

use crate::{
    gui_model::{MenuCommand, MenuState},
    input::{Action, KeyEvent},
    player_controls::{self, Command as PlayerCommand, Controls},
    shutdown_menu::ShutdownMenu,
    test_media::TestMedia,
    version_label,
};
use player::{Completion, Player};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};
use std::{
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    thread,
    time::{Duration, Instant},
};
slint::include_modules!();

#[derive(Clone, Debug)]
pub struct Options {
    pub videos: Vec<PathBuf>,
    pub keyboard: Option<PathBuf>,
    pub connector: Option<i32>,
    pub cycles: u32,
    pub kiosk: bool,
    pub state: Option<PathBuf>,
    pub jellyfin: bool,
    pub server: Option<String>,
    pub session_file: Option<PathBuf>,
}
pub fn command_line(args: &[String]) -> Result<(), String> {
    let mut videos = Vec::new();
    let mut keyboard = None;
    let mut connector = None;
    let mut cycles = 0;
    let mut kiosk = false;
    let mut state = None;
    let mut jellyfin = false;
    let mut server = None;
    let mut session_file = None;
    let mut seen = std::collections::HashSet::new();
    let mut index = 1;
    while index < args.len() {
        let flag = args[index].as_str();
        if flag != "--test-video" && !seen.insert(flag) {
            return Err(format!("Option doppelt angegeben: {flag}"));
        }
        if flag == "--kiosk" {
            kiosk = true;
            index += 1;
            continue;
        }
        if flag == "--jellyfin" {
            jellyfin = true;
            index += 1;
            continue;
        }
        let value = args
            .get(index + 1)
            .ok_or_else(|| format!("Wert fehlt für {flag}"))?;
        match flag {
            "--test-video" => videos.push(PathBuf::from(value)),
            "--input-device" => keyboard = Some(PathBuf::from(value)),
            "--state-file" => state = Some(PathBuf::from(value)),
            "--server-url" => {
                crate::jellyfin::address(value).map_err(|e| e.to_string())?;
                server = Some(value.clone());
            }
            "--session-file" => session_file = Some(PathBuf::from(value)),
            "--connector-id" => {
                let id: i32 = value.parse().map_err(|_| "Ungültige HDMI-Anschluss-ID")?;
                if id < 0 {
                    return Err("HDMI-Anschluss-ID muss nichtnegativ sein".into());
                }
                connector = Some(id);
            }
            "--cycle-test" => {
                cycles = value.parse().map_err(|_| "Ungültige Wechselzahl")?;
                if !(1..=100).contains(&cycles) {
                    return Err("Wechselzahl muss zwischen 1 und 100 liegen".into());
                }
            }
            _ => return Err(format!("Unbekannte Grafikoption: {flag}")),
        }
        index += 2;
    }
    jellyfin = jellyfin || server.is_some();
    if jellyfin && (session_file.is_none() || cycles > 0) {
        return Err(
            "Jellyfin benötigt --session-file und einen getrennten Lauf ohne --cycle-test".into(),
        );
    }
    run(Options {
        videos,
        keyboard,
        connector,
        cycles,
        kiosk,
        state,
        jellyfin,
        server,
        session_file,
    })
}
struct Session {
    player: Player,
    controls: Controls,
    started: Instant,
    auto_step: usize,
    remote: Option<crate::jellyfin::Reporter>,
    reported: Instant,
    seeking: player_controls::SeekPreview,
    chapters: Vec<u64>,
    marker_duration: Option<u64>,
    transition_target: Option<u64>,
    transition_error: Option<String>,
    frame_after: Option<u32>,
}
struct StreamSeek {
    was_paused: bool,
    focus: usize,
    started: Instant,
}
fn update_menu(window: &MenuWindow, menu: &MenuState) {
    window.set_selected_index(menu.selected() as i32);
    window.set_selected_name(menu.selected_name().into());
}
fn update_player(window: &MenuWindow, session: &mut Session) {
    let (actual_position, duration) = session.player.timing();
    let position = session
        .seeking
        .target
        .or(session.transition_target)
        .unwrap_or(actual_position);
    window.set_seeking(session.seeking.target.is_some() || session.transition_target.is_some());
    window.set_controls_visible(session.controls.visible);
    window.set_player_focused(session.controls.focused as i32);
    window.set_has_chapters(session.controls.has_chapters);
    if session.marker_duration != Some(duration) {
        window.set_chapter_markers(ModelRc::new(VecModel::from(
            player_controls::chapter_markers(&session.chapters, duration),
        )));
        session.marker_duration = Some(duration);
    }
    window.set_seek_status(
        if session.transition_target.is_some() {
            format!(
                "Ziel {} wird geladen · Zurück bricht ab",
                player_controls::time_label(position)
            )
        } else if session.seeking.target.is_some() {
            format!(
                "Ziel {} · Taste loslassen zum Springen",
                player_controls::time_label(position)
            )
        } else if let Some(error) = &session.transition_error {
            error.clone()
        } else if let Some(index) = session.chapters.iter().rposition(|&v| v <= position) {
            format!("Kapitel {} / {}", index + 1, session.chapters.len())
        } else {
            String::new()
        }
        .into(),
    );
    window.set_paused(session.player.paused());
    window.set_progress(if duration > 0 {
        (position as f32 / duration as f32).clamp(0.0, 1.0)
    } else {
        0.0
    });
    window.set_position_text(
        format!(
            "{} / {}",
            player_controls::time_label(position),
            if duration > 0 {
                player_controls::time_label(duration)
            } else {
                "--:--".into()
            }
        )
        .into(),
    );
}
pub fn run(options: Options) -> Result<(), String> {
    let media = TestMedia::new(options.videos.clone())?;
    media.validate()?;
    let mut keyboard = if options.keyboard.is_some() {
        Some(keyboard::Keyboard::open(options.keyboard.as_deref())?)
    } else {
        keyboard::Keyboard::open(None).ok()
    };
    let mut display = display::Display::open(options.connector)?;
    let mut cec = cec::Cec::new(display.connector_id());
    let software = display::software_window();
    slint::platform::set_platform(Box::new(display::Backend(software.clone())))
        .map_err(|e| e.to_string())?;
    let window = MenuWindow::new().map_err(|e| e.to_string())?;
    software.set_size(slint::PhysicalSize::new(display.size.0, display.size.1));
    let catalogue = media.titles();
    let restored = options
        .state
        .as_deref()
        .and_then(crate::session_state::Checkpoint::load)
        .and_then(|state| catalogue.iter().position(|t| t.id == state.title_id))
        .unwrap_or(0);
    let mut menu = MenuState::with_exit(
        catalogue,
        if options.cycles > 0 && media.file_count() == 1 {
            1
        } else {
            restored
        },
        !options.kiosk,
    );
    let labels: Vec<SharedString> = menu.labels().into_iter().map(Into::into).collect();
    window.set_titles(ModelRc::new(VecModel::from(labels)));
    window.set_local_system_start(media.titles().len() as i32);
    window.set_version_title(version_label().into());
    window.set_status_line(
        format!(
            "{} · LAN: wird geprüft · WLAN: wird geprüft",
            version_label()
        )
        .into(),
    );
    let mut network = host::Network::new();
    let mut clock = host::Clock::new();
    let mut shutdown = ShutdownMenu::default();
    let mut shutdown_since: Option<Instant> = None;
    let mut shutdown_worker: Option<thread::JoinHandle<Result<(), String>>> = None;
    let mut server = if options.jellyfin {
        Some(jellyfin::Connector::new(
            options.server.clone(),
            options.session_file.clone().ok_or("Sitzungspfad fehlt")?,
        ))
    } else {
        Some(jellyfin::Connector::local(preferences::state_path(
            options.state.as_deref(),
        )))
    };
    if let Some(server) = &mut server {
        server.draw(&window);
    }
    window.set_audio_status(
        if audio::device()?.is_some() {
            "HDMI-Ton · Stereo"
        } else {
            "Bildtest ohne Ton"
        }
        .into(),
    );
    window.set_status_text(
        if keyboard.is_some() {
            "Lokale Testvideos bereit."
        } else {
            "Bitte eine USB-Tastatur anschließen."
        }
        .into(),
    );
    update_menu(&window, &menu);
    window.show().map_err(|e| e.to_string())?;
    let quit = Arc::new(AtomicBool::new(false));
    let mut signals = Vec::new();
    for signal in [signal_hook::consts::SIGTERM, signal_hook::consts::SIGINT] {
        signals.push(signal_hook::flag::register(signal, quit.clone()).map_err(|e| e.to_string())?);
    }
    let mut active: Option<Session> = None;
    let mut pending_seek: Option<StreamSeek> = None;
    let mut completed = 0;
    let mut failures = 0;
    let mut menu_since = Instant::now();
    let mut last_position = Instant::now();
    let mut keyboard_retry = Instant::now();
    let mut checkpoint_time = Instant::now();
    display.draw(&software)?;
    eprintln!(
        "JELLYBOX_UI_READY persistent=true selected={} kiosk={}",
        menu.selected(),
        options.kiosk
    );
    if let Some(socket) = std::env::var_os("NOTIFY_SOCKET") {
        notify_ready(&socket)?;
    }
    let outcome = (|| -> Result<(), String> {
        loop {
            if quit.load(Ordering::Relaxed) {
                break;
            }
            slint::platform::update_timers_and_animations();
            if let Some(time) = clock.poll() {
                window.set_current_time(time.into());
            }
            if let Some(addresses) = network.poll() {
                let line = format!("{} · {addresses}", version_label());
                if window.get_status_line().as_str() != line {
                    window.set_status_line(line.into());
                    eprintln!("JELLYBOX_NETWORK updated=true");
                }
            }
            if let Some(server) = &mut server {
                server.poll();
                server.draw(&window);
            }
            if pending_seek.is_some() && server.as_ref().is_some_and(|s| s.seek_failed()) {
                let pending = pending_seek.take().expect("pending seek");
                server.as_mut().expect("server").abort_seek();
                if let Some(session) = &mut active {
                    session.player.restore_pause(pending.was_paused)?;
                    session.controls.set_paused(
                        pending.was_paused,
                        session.started.elapsed().as_millis() as u64,
                    );
                    session.transition_target = None;
                    session.transition_error =
                        Some("Sprung fehlgeschlagen. Bitte erneut versuchen.".into());
                    display.release_frame()?;
                    update_player(&window, session);
                }
                eprintln!("JELLYBOX_SEEK_TRANSITION failed=true previous_picture=true");
            }
            if pending_seek
                .as_ref()
                .is_some_and(|p| p.started.elapsed() >= Duration::from_secs(60))
            {
                let pending = pending_seek.take().expect("pending seek");
                server.as_mut().expect("server").abort_seek();
                if let Some(session) = &mut active {
                    session.player.restore_pause(pending.was_paused)?;
                    session.controls.set_paused(
                        pending.was_paused,
                        session.started.elapsed().as_millis() as u64,
                    );
                    session.transition_target = None;
                    session.transition_error =
                        Some("Sprung ohne Antwort. Bitte erneut versuchen.".into());
                    display.release_frame()?;
                    update_player(&window, session);
                }
            }
            if (active.is_none() || pending_seek.is_some()) && !shutdown.visible {
                if let Some(plan) = server.as_mut().and_then(|s| s.take_playback()) {
                    let previous = pending_seek.take();
                    let mut previous_reporter = None;
                    if previous.is_some() {
                        if let Some(session) = active.take() {
                            if let Some(reporter) = session.remote {
                                reporter.stop(session.player.timing().0, session.player.paused());
                                previous_reporter = Some(reporter);
                            }
                            session.player.finish(Completion::Stopped)?;
                        }
                    }
                    let audio_device = audio::device()?;
                    let result = Player::stream(
                        &plan,
                        display.fd(),
                        display.video_plane,
                        audio_device.as_deref(),
                    );
                    let connector = server.as_mut().expect("server");
                    match result {
                        Ok(player) => {
                            let mut controls = Controls::new(0);
                            controls.has_chapters = !plan.chapters.is_empty();
                            controls.set_paused(player.paused(), 0);
                            if let Some(previous) = &previous {
                                controls.focused = previous.focus;
                            }
                            let reporter = crate::jellyfin::Reporter::new_after(
                                connector.playback_session().map_err(|e| e.to_string())?,
                                &plan,
                                previous_reporter,
                            );
                            active = Some(Session {
                                player,
                                controls,
                                started: Instant::now(),
                                auto_step: 0,
                                remote: Some(reporter),
                                reported: Instant::now(),
                                seeking: Default::default(),
                                chapters: plan.chapters.clone(),
                                marker_duration: None,
                                transition_target: previous.as_ref().map(|_| plan.start_seconds),
                                transition_error: None,
                                frame_after: previous.as_ref().map(|_| 0),
                            });
                            window.set_selected_name(plan.title.into());
                            window.set_playing(true);
                            update_player(&window, active.as_mut().expect("stream"));
                            eprintln!(
                                "JELLYBOX_STREAM_START transport={} decoder=v4l2h264dec",
                                if plan.transport_stream {
                                    "http-ts"
                                } else {
                                    "http-mp4"
                                }
                            );
                            if previous.is_some() {
                                eprintln!(
                                    "JELLYBOX_SEEK_TRANSITION replaced=true menu_shown=false"
                                );
                            }
                        }
                        Err(_) => {
                            display.release_frame()?;
                            window.set_playing(false);
                            connector.playback_done(plan.start_seconds,Some("Stream konnte nicht gestartet werden. Bitte Netzwerk und Server prüfen."));
                        }
                    }
                    connector.draw(&window);
                }
            }
            let mut actions = Vec::new();
            if let Some(device) = &mut keyboard {
                match device.poll(
                    active.is_none()
                        && !shutdown.visible
                        && server.as_ref().is_some_and(|s| s.editing()),
                    active.is_some(),
                ) {
                    Ok(events) => {
                        actions = events;
                        if let Some(server) = &mut server {
                            for text in device.take_text() {
                                server.input_text(&text, text == "\u{8}");
                            }
                            server.draw(&window);
                        }
                    }
                    Err(error) if options.keyboard.is_some() => return Err(error),
                    Err(error) => {
                        eprintln!("JELLYBOX_INPUT disconnected: {error}");
                        keyboard = None;
                        actions.push(KeyEvent::Cancelled);
                        window.set_status_text(
                            if cec.connected() {
                                "USB-Tastatur getrennt. TV-Fernbedienung bleibt verfügbar."
                            } else {
                                "Bitte eine USB-Tastatur anschließen."
                            }
                            .into(),
                        );
                    }
                }
            } else if keyboard_retry.elapsed() >= Duration::from_secs(1) {
                keyboard_retry = Instant::now();
                if let Ok(device) = keyboard::Keyboard::open(None) {
                    keyboard = Some(device);
                    window.set_status_text("Lokale Testvideos bereit.".into());
                    eprintln!("JELLYBOX_INPUT connected=true");
                }
            }
            actions.extend(cec.poll(active.is_some()));
            if let Some(status) = cec.status_change() {
                window.set_input_status(status.into());
                if keyboard.is_none() && cec.connected() {
                    window.set_status_text("Lokale Testvideos bereit.".into());
                }
            }
            if let Some(session) = &mut active {
                if checkpoint_time.elapsed() >= Duration::from_secs(1) {
                    save_checkpoint(&options, &menu, session)?;
                    checkpoint_time = Instant::now();
                }
                if options.cycles > 0 {
                    let sequence = [
                        (650, KeyEvent::Press(Action::PlayPause)),
                        (1050, KeyEvent::Press(Action::PlayPause)),
                        (1400, KeyEvent::Press(Action::Rewind)),
                        (1550, KeyEvent::Release(Action::Rewind)),
                        (1950, KeyEvent::Press(Action::Back)),
                        (2100, KeyEvent::Press(Action::Left)),
                        (2300, KeyEvent::Press(Action::Left)),
                        (2450, KeyEvent::Press(Action::Select)),
                    ];
                    let steps = if media.file_count() > 1 || completed + 1 == options.cycles {
                        2
                    } else {
                        sequence.len()
                    };
                    while session.auto_step < steps
                        && session.started.elapsed().as_millis() >= sequence[session.auto_step].0
                    {
                        actions.push(sequence[session.auto_step].1);
                        session.auto_step += 1;
                    }
                }
            } else if options.cycles > 0 && menu_since.elapsed() >= Duration::from_millis(900) {
                if completed >= options.cycles {
                    break;
                }
                if media.file_count() > 1 {
                    menu = MenuState::with_exit(
                        media.titles(),
                        completed as usize % media.file_count(),
                        !options.kiosk,
                    );
                    update_menu(&window, &menu);
                }
                actions.push(KeyEvent::Press(Action::Select));
            }
            let mut completion = None;
            let mut stream_error = None;
            for event in actions {
                let action = match event {
                    KeyEvent::Release(action) => {
                        if let Some(session) = &mut active {
                            session
                                .seeking
                                .release(action, session.started.elapsed().as_millis() as u64);
                        }
                        continue;
                    }
                    KeyEvent::Cancelled => {
                        if let Some(session) = &mut active {
                            session.seeking.cancel();
                            update_player(&window, session);
                        }
                        continue;
                    }
                    KeyEvent::Repeat(action)
                        if active.is_some()
                            && matches!(
                                action,
                                Action::Select
                                    | Action::Up
                                    | Action::Down
                                    | Action::Rewind
                                    | Action::FastForward
                                    | Action::PreviousChapter
                                    | Action::NextChapter
                            ) =>
                    {
                        let session = active.as_mut().expect("player");
                        session
                            .seeking
                            .heartbeat(action, session.started.elapsed().as_millis() as u64);
                        continue;
                    }
                    KeyEvent::Press(action) | KeyEvent::Repeat(action) => action,
                };
                if pending_seek.is_some() {
                    if action == Action::Back {
                        let pending = pending_seek.take().expect("pending seek");
                        server.as_mut().expect("server").abort_seek();
                        if let Some(session) = &mut active {
                            session.player.restore_pause(pending.was_paused)?;
                            session.controls.set_paused(
                                pending.was_paused,
                                session.started.elapsed().as_millis() as u64,
                            );
                            session.transition_target = None;
                            display.release_frame()?;
                            update_player(&window, session);
                        }
                        eprintln!("JELLYBOX_SEEK_TRANSITION cancelled=true previous_picture=true");
                    }
                    continue;
                }
                if shutdown.visible {
                    if shutdown.action(action) {
                        shutdown_since = Some(Instant::now());
                        window.set_shutdown_message("Ausschalten wird vorbereitet …".into());
                        eprintln!("JELLYBOX_POWER confirmed=true");
                    }
                    continue;
                }
                if let Some(server) = &mut server {
                    if server.visible {
                        server.action(action);
                        if server.take_cec_request() {
                            cec.reconnect();
                        }
                        if server.take_shutdown_request() {
                            shutdown.open();
                            eprintln!("JELLYBOX_POWER dialog=true");
                            window.set_shutdown_message("JellyBox und den Raspberry Pi jetzt ausschalten? Zum Einschalten ist anschließend die Stromversorgung oder ein vorhandener Einschalter nötig.".into());
                        }
                        server.draw(&window);
                        continue;
                    }
                    if active.is_none() && action == Action::Back {
                        server.show();
                        server.draw(&window);
                        continue;
                    }
                }
                if let Some(session) = &mut active {
                    let elapsed = session.started.elapsed().as_millis() as u64;
                    session.transition_error = None;
                    session.controls.touch(elapsed);
                    let had_preview = session.seeking.target.is_some();
                    if session.seeking.intercept(action) {
                        if action == Action::Back {
                            eprintln!("JELLYBOX_SEEK cancelled=true");
                        }
                        update_player(&window, session);
                        continue;
                    }
                    if had_preview && session.seeking.target.is_none() {
                        eprintln!("JELLYBOX_SEEK cancelled=true reason=focus");
                    }
                    let was_visible = session.controls.visible;
                    let was_focused = session.controls.focused;
                    let command = session.controls.action(action, elapsed);
                    match command {
                        Some(PlayerCommand::TogglePause) => {
                            if let Err(error) = session.player.toggle() {
                                if session.remote.is_none() {
                                    return Err(error);
                                }
                                stream_error = Some(error);
                                completion = Some(Completion::Stopped);
                            }
                            if let Some(reporter) = &session.remote {
                                reporter
                                    .progress(session.player.timing().0, session.player.paused());
                            }
                            session
                                .controls
                                .set_paused(session.player.paused(), elapsed);
                        }
                        Some(PlayerCommand::Stop) => completion = Some(Completion::Stopped),
                        Some(PlayerCommand::Seek(delta)) => {
                            let (position, duration) = session.player.timing();
                            session.seeking.step(delta, position, duration, elapsed);
                            session.seeking.hold(action, elapsed);
                        }
                        Some(PlayerCommand::Chapter(next)) => {
                            session.seeking.chapter(
                                next,
                                &session.chapters,
                                session.player.timing().0,
                                elapsed,
                            );
                            session.seeking.hold(action, elapsed);
                        }
                        None => {}
                    }
                    if was_visible != session.controls.visible
                        || was_focused != session.controls.focused
                    {
                        eprintln!(
                            "JELLYBOX_OVERLAY visible={} focused={}",
                            session.controls.visible, session.controls.focused
                        );
                    }
                    update_player(&window, session);
                } else {
                    match menu.action(action) {
                        Some(MenuCommand::Settings) => {
                            if let Some(server) = &mut server {
                                server.open_settings();
                                server.draw(&window);
                            }
                        }
                        Some(MenuCommand::Quit) => return Ok(()),
                        Some(MenuCommand::Shutdown) => {
                            shutdown.open();
                            eprintln!("JELLYBOX_POWER dialog=true");
                            window.set_shutdown_message("JellyBox und den Raspberry Pi jetzt ausschalten? Zum Einschalten ist anschließend die Stromversorgung oder ein vorhandener Einschalter nötig.".into());
                        }
                        Some(MenuCommand::Play(_)) => {
                            if let Some(server) = &mut server {
                                server.release_artwork();
                            }
                            let path = media
                                .path(menu.selected())
                                .ok_or("Keine Testdatei zur Auswahl")?;
                            let audio_device = audio::device()?;
                            window.set_audio_status(
                                if audio_device.is_some() {
                                    "HDMI-Ton · Stereo"
                                } else {
                                    "Bildtest ohne Ton"
                                }
                                .into(),
                            );
                            match Player::start(
                                path,
                                display.fd(),
                                display.video_plane,
                                audio_device.as_deref(),
                            ) {
                                Ok(player) => {
                                    active = Some(Session {
                                        player,
                                        controls: Controls::new(0),
                                        started: Instant::now(),
                                        auto_step: 0,
                                        remote: None,
                                        reported: Instant::now(),
                                        seeking: Default::default(),
                                        chapters: vec![],
                                        marker_duration: None,
                                        transition_target: None,
                                        transition_error: None,
                                        frame_after: None,
                                    });
                                    window.set_status_text("".into());
                                    window.set_playing(true);
                                    update_player(&window, active.as_mut().expect("new session"));
                                    eprintln!(
                                        "JELLYBOX_PLAYBACK_START selected={}",
                                        menu.selected()
                                    );
                                }
                                Err(e) => {
                                    failures += 1;
                                    eprintln!("JELLYBOX_PLAYBACK_ERROR {e}");
                                    window.set_status_text("Video konnte nicht gestartet werden. Bitte Testdatei prüfen.".into());
                                    if options.cycles > 0 {
                                        return Err(e);
                                    }
                                }
                            }
                        }
                        None => {}
                    }
                    update_menu(&window, &menu);
                }
            }
            if let Some(started) = shutdown_since {
                if active.is_none() && server.as_ref().is_none_or(|s| s.shutdown_ready()) {
                    shutdown_since = None;
                    shutdown_worker = Some(host::poweroff());
                } else if started.elapsed() >= Duration::from_secs(15) {
                    shutdown_since = None;
                    shutdown.failed();
                    window.set_shutdown_message("Vorbereitung noch nicht abgeschlossen. Ausschalten wurde abgebrochen; bitte nach dem Speichern erneut versuchen.".into());
                }
            }
            if shutdown_worker
                .as_ref()
                .is_some_and(|worker| worker.is_finished())
            {
                let result = shutdown_worker
                    .take()
                    .expect("shutdown worker")
                    .join()
                    .unwrap_or_else(|_| Err("Ausschalten konnte nicht angefordert werden.".into()));
                match result {
                    Ok(()) => {
                        eprintln!("JELLYBOX_POWER accepted=true");
                        window.set_shutdown_message("Der Raspberry Pi fährt herunter. Bitte das Ende des Herunterfahrens abwarten, bevor du den Strom trennst.".into());
                    }
                    Err(error) => {
                        eprintln!("JELLYBOX_POWER accepted=false");
                        shutdown.failed();
                        window.set_shutdown_message(error.into());
                    }
                }
            }
            window.set_shutdown_visible(shutdown.visible);
            window.set_shutdown_confirm(shutdown.confirm_selected);
            window.set_shutdown_busy(shutdown.busy);
            if let Some(session) = &mut active {
                match session.player.poll() {
                    Ok(true) if pending_seek.is_none() => completion = Some(Completion::Ended),
                    Ok(true) => {}
                    Err(e) => {
                        eprintln!("JELLYBOX_PLAYBACK_ERROR {e}");
                        if session.remote.is_none() {
                            return Err(e);
                        }
                        stream_error = Some(e);
                        completion = Some(Completion::Stopped);
                    }
                    Ok(false) => {}
                }
                if session.frame_after.is_some_and(|count| {
                    session
                        .player
                        .picture_after(count, session.transition_target)
                }) && display.video_present()
                {
                    display.release_frame()?;
                    session.frame_after = None;
                    session.transition_target = None;
                }
                session
                    .seeking
                    .advance(session.started.elapsed().as_millis() as u64);
                if completion.is_none()
                    && pending_seek.is_none()
                    && session.remote.as_ref().is_none_or(|r| r.ready())
                    && session.frame_after.is_none()
                    && session.player.picture_after(0, None)
                {
                    if let Some(target) = session
                        .seeking
                        .take_ready(session.started.elapsed().as_millis() as u64)
                    {
                        eprintln!(
                            "JELLYBOX_SEEK target={target} remote={} paused={}",
                            session.remote.is_some(),
                            session.player.paused()
                        );
                        match session
                            .player
                            .snapshot(display.size)
                            .and_then(|frame| display.hold_frame(&frame))
                        {
                            Ok(()) => {}
                            Err(_) => {
                                eprintln!("JELLYBOX_SEEK_FRAME unavailable=true menu_shown=false")
                            }
                        }
                        let before_picture = session.player.picture_count();
                        if session.remote.is_some() {
                            let was_paused = session.player.paused();
                            pending_seek = Some(StreamSeek {
                                was_paused,
                                focus: session.controls.focused,
                                started: Instant::now(),
                            });
                            session.transition_target = Some(target);
                            session.player.hold()?;
                            server.as_mut().expect("server").seek(target, was_paused);
                            eprintln!("JELLYBOX_SEEK_TRANSITION preparing=true menu_shown=false");
                        } else if let Err(error) = session.player.seek_to(target) {
                            window.set_status_text(error.into());
                            display.release_frame()?;
                        } else {
                            session.frame_after = Some(before_picture);
                            session.transition_target = Some(target);
                        }
                    }
                }
                if let Some(reporter) = &session.remote {
                    if session.reported.elapsed() >= Duration::from_secs(5) {
                        reporter.progress(session.player.timing().0, session.player.paused());
                        session.reported = Instant::now();
                    }
                }
                let before = session.controls.visible;
                if session.seeking.target.is_none()
                    && session.transition_target.is_none()
                    && pending_seek.is_none()
                {
                    session
                        .controls
                        .tick(session.started.elapsed().as_millis() as u64);
                }
                if before != session.controls.visible {
                    eprintln!(
                        "JELLYBOX_OVERLAY visible={} timeout=true",
                        session.controls.visible
                    );
                    update_player(&window, session);
                }
                if last_position.elapsed()
                    >= Duration::from_millis(if session.seeking.target.is_some() {
                        40
                    } else {
                        250
                    })
                {
                    update_player(&window, session);
                    last_position = Instant::now();
                }
            }
            if let Some(completion) = completion {
                if pending_seek.take().is_some() {
                    server.as_mut().expect("server").abort_seek();
                }
                if let Some(session) = &active {
                    save_checkpoint(&options, &menu, session)?;
                }
                let session = active.take().expect("completion has player");
                let position = session.player.timing().0;
                if let Some(reporter) = session.remote {
                    reporter.stop(position, session.player.paused());
                    let connector = server.as_mut().expect("server");
                    connector.retire_reporter(reporter);
                    connector.playback_done(
                        if completion == Completion::Ended {
                            0
                        } else {
                            position
                        },
                        stream_error.as_deref(),
                    );
                    connector.draw(&window);
                }
                window.set_playing(false);
                pending_seek = None;
                display.release_frame()?;
                display.draw(&software)?;
                let report = session.player.finish(completion)?;
                update_menu(&window, &menu);
                completed += 1;
                eprintln!("JELLYBOX_PLAYBACK_DONE cycle={completed} selected={} result={:?} rendered={} dropped={} pauses={} resumes={} seeks={} audio_samples={} buffer_stalls={}",menu.selected(),report.completion,report.rendered,report.dropped,report.pauses,report.resumes,report.seeks,report.audio_samples,report.buffer_stalls);
                let expected_end = media.file_count() > 1 || completed == options.cycles;
                if options.cycles > 0
                    && (report.rendered == 0
                        || report.dropped != 0
                        || report.pauses != 1
                        || report.resumes != 1
                        || report.seeks != u32::from(!expected_end)
                        || report.completion
                            != if expected_end {
                                Completion::Ended
                            } else {
                                Completion::Stopped
                            })
                {
                    return Err("Playerleisten-Wechseltest fehlgeschlagen".into());
                }
                window.set_status_text(
                    if completion == Completion::Stopped {
                        "Wiedergabe gestoppt. Deine Auswahl ist erhalten."
                    } else {
                        "Wiedergabe beendet. Deine Auswahl ist erhalten."
                    }
                    .into(),
                );
                menu_since = Instant::now();
                eprintln!(
                    "JELLYBOX_MENU_READY selected={} persistent=true",
                    menu.selected()
                );
            }
            display.draw(&software)?;
            thread::sleep(Duration::from_millis(20));
        }
        Ok(())
    })();
    if let Some(session) = active.take() {
        let saved = save_checkpoint(&options, &menu, &session);
        if let Some(reporter) = &session.remote {
            reporter.stop(session.player.timing().0, session.player.paused());
        }
        if let Some(reporter) = session.remote {
            reporter.finish();
        }
        let _ = session.player.finish(Completion::Stopped);
        if let Err(e) = saved {
            eprintln!("Status konnte nicht gesichert werden: {e}");
            return Err(e);
        }
    }
    for signal in signals {
        signal_hook::low_level::unregister(signal);
    }
    eprintln!(
        "JELLYBOX_SESSION_END cycles={completed} errors={failures} selected={}",
        menu.selected()
    );
    outcome
}
fn save_checkpoint(options: &Options, menu: &MenuState, session: &Session) -> Result<(), String> {
    if session.remote.is_some() {
        return Ok(());
    }
    if let Some(path) = &options.state {
        crate::session_state::Checkpoint {
            title_id: menu
                .selected_title_id()
                .ok_or("Kein Titel für den Wiedergabestand")?
                .to_owned(),
            position_seconds: session.player.timing().0,
        }
        .save(path)
        .map_err(|e| format!("Wiedergabestand sichern: {e}"))?;
    }
    Ok(())
}
fn notify_ready(path: &std::ffi::OsStr) -> Result<(), String> {
    use std::os::{
        linux::net::SocketAddrExt,
        unix::{
            ffi::OsStrExt,
            net::{SocketAddr, UnixDatagram},
        },
    };
    let socket = UnixDatagram::unbound().map_err(|e| e.to_string())?;
    let bytes = path.as_bytes();
    let address = if bytes.first() == Some(&b'@') {
        SocketAddr::from_abstract_name(&bytes[1..])
    } else {
        SocketAddr::from_pathname(path)
    }
    .map_err(|e| e.to_string())?;
    socket
        .send_to_addr(b"READY=1\nSTATUS=Menue bereit", &address)
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "explicit software-rendered layout inspection; never opens DRM or requests shutdown"]
    fn render_menu_layouts() {
        use slint::platform::software_renderer::PremultipliedRgbaColor;
        use slint::Model;
        use std::{fs, io::Write};
        let destination = PathBuf::from(
            std::env::var_os("JELLYBOX_LAYOUT_OUT").expect("layout output directory"),
        );
        fs::create_dir_all(&destination).unwrap();
        let software = slint::platform::software_renderer::MinimalSoftwareWindow::new(
            slint::platform::software_renderer::RepaintBufferType::NewBuffer,
        );
        slint::platform::set_platform(Box::new(display::Backend(software.clone()))).unwrap();
        let window = MenuWindow::new().unwrap();
        window.set_version_title(version_label().into());
        window.set_status_line(
            format!(
                "{} · LAN: nicht verbunden · WLAN: 192.0.2.7",
                version_label()
            )
            .into(),
        );
        window.set_titles(ModelRc::new(VecModel::from(
            [
                "Testvideo 1",
                "Testvideo 2",
                "Testvideo 3",
                "JellyBox ausschalten",
                "Einstellungen",
                "Beenden",
            ]
            .into_iter()
            .map(Into::into)
            .collect::<Vec<_>>(),
        )));
        window.set_selected_index(4);
        window.set_local_system_start(3);
        window.set_selected_name("Einstellungen".into());
        window.set_input_status("TV-Fernbedienung nicht verfügbar. USB-Tastatur verwenden.".into());
        window.set_status_text("Lokale Testvideos bereit.".into());
        window.set_audio_status("Bildtest ohne Ton".into());
        window.set_current_time("20:15".into());
        window.set_shutdown_message("JellyBox und den Raspberry Pi jetzt ausschalten? Zum Einschalten ist anschließend die Stromversorgung oder ein vorhandener Einschalter nötig.".into());
        window.show().unwrap();
        let local_titles = window.get_titles();
        for (width, height) in [(1920, 1080), (1280, 720)] {
            software.set_size(slint::PhysicalSize::new(width, height));
            let mut pixels = vec![PremultipliedRgbaColor::default(); (width * height) as usize];
            for mode in [
                "local",
                "local-long",
                "navigation",
                "navigation-power",
                "management",
                "address",
                "search",
                "remove",
                "waiting",
                "libraries",
                "home",
                "home-favorites",
                "home-random",
                "home-more",
                "home-all",
                "series",
                "series-last",
                "series-empty",
                "home-all-large",
                "home-empty",
                "home-settings",
                "list",
                "list-last",
                "short",
                "poster",
                "poster-dense",
                "poster-large",
                "cards",
                "hero",
                "hero-new",
                "cards-dense",
                "cards-large",
                "cards-last",
                "posters-missing",
                "empty",
                "settings",
                "settings-actions",
                "settings-root",
                "settings-cec",
                "system-info",
                "settings-system",
                "help",
                "detail",
                "detail-missing",
                "error",
                "confirmation",
                "player-seek",
                "player-chapters",
                "player-paused",
                "player-markers-dense",
                "player-markers-unknown",
            ] {
                if mode == "local-long" {
                    window.set_titles(ModelRc::new(VecModel::from(
                        (0..12)
                            .map(|i| SharedString::from(format!("Lokaler Titel {}", i + 1)))
                            .collect::<Vec<_>>(),
                    )));
                    window.set_selected_index(11);
                    window.set_local_system_start(12);
                } else {
                    window.set_titles(local_titles.clone());
                    window.set_selected_index(4);
                    window.set_local_system_start(3);
                }
                let mut connector = jellyfin::Connector::layout_fixture(mode);
                connector.draw(&window);
                if window.get_media_page() {
                    assert_eq!(window.get_jellyfin_actions().row_count(), 0);
                    assert!(
                        window.get_media_cards().row_count()
                            <= (window.get_media_columns() * window.get_media_rows()) as usize
                    );
                }
                window.set_playing(mode.starts_with("player-"));
                window.set_controls_visible(mode.starts_with("player-"));
                window.set_paused(mode == "player-paused");
                window.set_has_chapters(
                    mode.starts_with("player-markers") || mode == "player-chapters",
                );
                let chapters: Vec<_> = if mode == "player-markers-dense" {
                    (0..1000).map(|v| v * 7).collect()
                } else if mode == "player-chapters" {
                    (0..12).map(|v| v * 600).collect()
                } else {
                    vec![]
                };
                window.set_chapter_markers(ModelRc::new(VecModel::from(
                    player_controls::chapter_markers(
                        &chapters,
                        if mode == "player-markers-unknown" {
                            0
                        } else {
                            7200
                        },
                    ),
                )));
                window.set_player_focused(if mode == "player-chapters" { 5 } else { 3 });
                window.set_selected_name(
                    if mode.starts_with("player-") {
                        "Ein langer Filmtitel mit Spulvorschau"
                    } else {
                        "Einstellungen"
                    }
                    .into(),
                );
                window.set_position_text("72:30 / 120:00".into());
                window.set_seek_status(
                    if mode == "player-chapters" {
                        "Kapitel 6 / 12"
                    } else {
                        "Spulen · Ziel 72:30"
                    }
                    .into(),
                );
                window.set_progress(0.6);
                window.set_jellyfin_visible(
                    !mode.starts_with("local")
                        && mode != "confirmation"
                        && !mode.starts_with("player-"),
                );
                window.set_shutdown_visible(mode == "confirmation");
                window.window().request_redraw();
                assert!(software.draw_if_needed(|r| {
                    r.render(&mut pixels, width as usize);
                }));
                let mut file = std::io::BufWriter::new(
                    fs::File::create(destination.join(format!("{mode}-{width}.ppm"))).unwrap(),
                );
                write!(file, "P6\n{width} {height}\n255\n").unwrap();
                let rgba: &[u8] = bytemuck::cast_slice(&pixels);
                for pixel in rgba.chunks_exact(4) {
                    file.write_all(&pixel[..3]).unwrap();
                }
                file.flush().unwrap();
            }
        }
    }
    #[test]
    fn invalid_options_fail_without_opening_a_window() {
        for args in [
            vec!["--gui", "--test-video"],
            vec!["--gui", "--cycle-test", "0"],
            vec!["--gui", "--connector-id", "-1"],
            vec!["--gui", "--input-device", "a", "--input-device", "b"],
            vec!["--gui", "--kiosk", "--kiosk"],
        ] {
            assert!(command_line(&args.into_iter().map(Into::into).collect::<Vec<_>>()).is_err());
        }
    }
    #[test]
    fn absent_file_fails_before_any_device_is_opened() {
        assert!(command_line(&[
            "--gui".into(),
            "--test-video".into(),
            "/jellybox-missing-gui-test-file.mp4".into()
        ])
        .unwrap_err()
        .contains("Testdatei"));
    }
}
