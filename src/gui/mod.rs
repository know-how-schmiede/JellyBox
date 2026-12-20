//! Linux-only prototype. A short-lived Slint process releases DRM before playback.
mod keyboard;
mod player;

use crate::{
    catalog::{demo_servers, Title},
    gui_model::{parse_window_reply, MenuCommand, MenuState},
    input::Action,
    version_label,
};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};
use std::{
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
    thread,
    time::Duration,
};

slint::include_modules!();

#[derive(Clone, Debug)]
pub struct Options {
    pub video: PathBuf,
    pub keyboard: Option<PathBuf>,
    pub connector: Option<i32>,
    pub cycles: u32,
}

pub fn command_line(args: &[String]) -> Result<(), String> {
    let internal = args.first().is_some_and(|arg| arg == "--gui-window");
    let mut video = None;
    let mut keyboard = None;
    let mut connector = None;
    let mut cycles = 0;
    let mut selected = 0;
    let mut status = String::new();
    let mut automatic = None;
    let mut seen = std::collections::HashSet::new();
    let mut index = 1;
    while index < args.len() {
        let flag = args[index].as_str();
        if !seen.insert(flag) {
            return Err(format!("Option doppelt angegeben: {flag}"));
        }
        let value = args
            .get(index + 1)
            .ok_or_else(|| format!("Wert fehlt für {flag}"))?;
        match flag {
            "--test-video" if !internal => video = Some(PathBuf::from(value)),
            "--input-device" => keyboard = Some(PathBuf::from(value)),
            "--connector-id" if !internal => {
                let parsed: i32 = value.parse().map_err(|_| "Ungültige HDMI-Anschluss-ID")?;
                if parsed < 0 {
                    return Err("HDMI-Anschluss-ID muss nichtnegativ sein".into());
                }
                connector = Some(parsed);
            }
            "--cycle-test" if !internal => {
                cycles = value.parse::<u32>().map_err(|_| "Ungültige Wechselzahl")?;
                if !(1..=100).contains(&cycles) {
                    return Err("Wechselzahl muss zwischen 1 und 100 liegen".into());
                }
            }
            "--selected-index" if internal => {
                selected = value.parse().map_err(|_| "Ungültige Auswahl")?
            }
            "--status" if internal => status = value.clone(),
            "--automatic" if internal && (value == "play" || value == "quit") => {
                automatic = Some(value.clone())
            }
            _ => return Err(format!("Unbekannte Grafikoption: {flag}")),
        }
        index += 2;
    }
    if internal {
        if selected > titles().len() {
            return Err("Titelauswahl außerhalb der Liste".into());
        }
        window(selected, &status, keyboard.as_deref(), automatic.as_deref())
    } else {
        run(Options {
            video: video.ok_or("--test-video mit lokalem Dateipfad ist erforderlich")?,
            keyboard,
            connector,
            cycles,
        })
    }
}

fn titles() -> Vec<Title> {
    demo_servers().remove(0).titles
}

fn update_menu(window: &MenuWindow, state: &Arc<Mutex<MenuState>>, action: Action) {
    let mut state = state.lock().expect("menu state lock");
    let command = state.action(action);
    window.set_selected_index(state.selected() as i32);
    window.set_selected_name(state.selected_name().into());
    if let Some(command) = command {
        match command {
            MenuCommand::Play(index) => println!("JELLYBOX_UI PLAY {index}"),
            MenuCommand::Quit => println!("JELLYBOX_UI QUIT"),
        }
        let _ = slint::quit_event_loop();
    }
}

pub fn window(
    selected: usize,
    status: &str,
    keyboard_path: Option<&Path>,
    automatic: Option<&str>,
) -> Result<(), String> {
    let window = MenuWindow::new().map_err(|error| error.to_string())?;
    let state = Arc::new(Mutex::new(MenuState::new(titles(), selected)));
    {
        let state = state.lock().map_err(|error| error.to_string())?;
        let labels: Vec<SharedString> = state.labels().into_iter().map(Into::into).collect();
        window.set_titles(ModelRc::new(VecModel::from(labels)));
        window.set_selected_index(state.selected() as i32);
        window.set_selected_name(state.selected_name().into());
    }
    window.set_version_title(version_label().into());
    window.set_status_text(status.into());
    let mut keyboard = keyboard::Keyboard::open(keyboard_path)?;
    let quit = Arc::new(AtomicBool::new(false));
    let thread_quit = quit.clone();
    let weak = window.as_weak();
    let input_state = state.clone();
    let input_thread = thread::spawn(move || {
        while !thread_quit.load(Ordering::Acquire) {
            match keyboard.poll() {
                Ok(actions) => {
                    for action in actions {
                        let state = input_state.clone();
                        if weak
                            .upgrade_in_event_loop(move |window| {
                                update_menu(&window, &state, action)
                            })
                            .is_err()
                        {
                            return;
                        }
                    }
                }
                Err(error) => {
                    eprintln!("{error}");
                    let _ = weak.upgrade_in_event_loop(|_| {
                        println!("JELLYBOX_UI ERROR");
                        let _ = slint::quit_event_loop();
                    });
                    return;
                }
            }
            thread::sleep(Duration::from_millis(20));
        }
    });
    let timer = slint::Timer::default();
    if let Some(automatic) = automatic {
        let weak = window.as_weak();
        let state = state.clone();
        let exit = automatic == "quit";
        timer.start(
            slint::TimerMode::SingleShot,
            Duration::from_millis(900),
            move || {
                if exit {
                    println!("JELLYBOX_UI QUIT");
                    let _ = slint::quit_event_loop();
                } else if let Some(window) = weak.upgrade() {
                    update_menu(&window, &state, Action::Select);
                }
            },
        );
    }
    let result = window
        .show()
        .and_then(|_| {
            eprintln!("JELLYBOX_UI_READY selected={selected}");
            slint::run_event_loop()
        })
        .map_err(|error| error.to_string());
    quit.store(true, Ordering::Release);
    input_thread
        .join()
        .map_err(|_| "Tastaturthread wurde unerwartet beendet".to_string())?;
    result
}

fn window_request(
    options: &Options,
    selected: usize,
    status: &str,
    automatic: Option<&str>,
) -> Result<MenuCommand, String> {
    let mut command = Command::new(std::env::current_exe().map_err(|error| error.to_string())?);
    command.args([
        "--gui-window",
        "--selected-index",
        &selected.to_string(),
        "--status",
        status,
    ]);
    command.env("SLINT_BACKEND", "linuxkms-software");
    if let Some(path) = &options.keyboard {
        command.arg("--input-device").arg(path);
    }
    if let Some(action) = automatic {
        command.args(["--automatic", action]);
    }
    let output = command
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .output()
        .map_err(|error| error.to_string())?;
    if !output.status.success() {
        return Err(format!("Grafikfenster endete mit {}", output.status));
    }
    parse_window_reply(&String::from_utf8_lossy(&output.stdout), titles().len())
}

pub fn run(options: Options) -> Result<(), String> {
    if !options.video.is_file() {
        return Err("Die lokale Testdatei fehlt".into());
    }
    let mut selected = if options.cycles > 0 { 1 } else { 0 };
    let mut status = "Pfeiltasten wählen einen Titel. Enter startet das Testvideo.".to_string();
    let mut completed = 0;
    let mut failures = 0;
    loop {
        let automatic = if options.cycles == 0 {
            None
        } else if completed < options.cycles {
            Some("play")
        } else {
            Some("quit")
        };
        let command = window_request(&options, selected, &status, automatic)?;
        match command {
            MenuCommand::Quit => {
                eprintln!(
                    "JELLYBOX_SESSION_END cycles={completed} errors={failures} selected={selected}"
                );
                return if failures == 0 {
                    Ok(())
                } else {
                    Err("Wiedergabefehler im Wechseltest".into())
                };
            }
            MenuCommand::Play(index) => {
                if options.cycles > 0 && index != selected {
                    return Err("Fokus im Wechseltest nicht wiederhergestellt".into());
                }
                selected = index;
                match player::play(
                    &options.video,
                    options.keyboard.as_deref(),
                    options.connector,
                    options.cycles > 0,
                ) {
                    Ok(report) => {
                        if options.cycles > 0
                            && (report.pauses != 1 || report.resumes != 1 || report.rendered == 0)
                        {
                            return Err(
                                "Pause/Fortsetzen oder Bildausgabe im Wechseltest fehlgeschlagen"
                                    .into(),
                            );
                        }
                        completed += 1;
                        status = match report.completion {
                            player::Completion::Stopped => {
                                "Wiedergabe gestoppt. Deine Auswahl ist erhalten.".into()
                            }
                            player::Completion::Ended => {
                                "Wiedergabe beendet. Deine Auswahl ist erhalten.".into()
                            }
                        };
                        eprintln!("JELLYBOX_PLAYBACK_DONE cycle={completed} selected={selected} result={:?} rendered={} dropped={} pauses={} resumes={}",
                            report.completion, report.rendered, report.dropped, report.pauses, report.resumes);
                    }
                    Err(error) => {
                        failures += 1;
                        eprintln!("JELLYBOX_PLAYBACK_ERROR {error}");
                        status = "Video konnte nicht gestartet werden. Bitte Testdatei und Bildschirm prüfen.".into();
                        if options.cycles > 0 {
                            return Err(error);
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_options_fail_without_opening_a_window() {
        for input in [
            vec!["--gui", "--test-video"],
            vec!["--gui", "--cycle-test", "0"],
            vec!["--gui", "--cycle-test", "101"],
            vec!["--gui", "--connector-id", "-1"],
            vec!["--gui", "--connector-id", "x"],
            vec!["--gui", "--input-device", "a", "--input-device", "b"],
            vec!["--gui-window", "--selected-index", "99"],
            vec!["--gui-window", "--automatic", "invalid"],
        ] {
            let args: Vec<String> = input.into_iter().map(Into::into).collect();
            assert!(command_line(&args).is_err());
        }
    }

    #[test]
    fn absent_local_file_fails_before_any_gui_process_is_started() {
        let args = [
            "--gui".into(),
            "--test-video".into(),
            "/jellybox-missing-gui-test-file.mp4".into(),
        ];
        assert!(command_line(&args).unwrap_err().contains("Testdatei"));
    }
}
