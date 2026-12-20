use std::{
    io::Write,
    process::{Command, Stdio},
};

fn demo(input: &str) -> String {
    let mut process = Command::new(env!("CARGO_BIN_EXE_jellybox"))
        .arg("--demo")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    process
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    let output = process.wait_with_output().unwrap();
    assert!(output.status.success());
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn version_works_outside_repository() {
    let output = Command::new(env!("CARGO_BIN_EXE_jellybox"))
        .arg("--version")
        .current_dir(std::env::temp_dir())
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap().trim(),
        jellybox::version_label()
    );
}

#[test]
fn eof_and_quit_end_the_demo() {
    for input in ["", "quit\nok\n"] {
        let output = demo(input);
        assert!(output.starts_with(&jellybox::version_label()));
        assert!(output.ends_with("Demo beendet.\n"));
        assert!(!output.contains("Details\n"));
    }
}

#[test]
fn scripted_demo_covers_pause_stop_end_empty_list_and_back() {
    let output = demo("ok\nrunter\nok\nok\nplaypause\nplaypause\nstopp\nok\nende\nzurueck\nzurueck\nrunter\nok\nok\nhilfe\nunbekannt\nquit\n");
    for expected in [
        "Tiefblau",
        "Pausiert",
        "Fortgesetzt",
        "Manuell gestoppt",
        "Reguläres Medienende",
        "ist leer",
        "Unbekannter Befehl",
    ] {
        assert!(output.contains(expected), "Missing demo output: {expected}");
    }
}

#[test]
fn invalid_option_has_a_nonzero_exit_status() {
    let output = Command::new(env!("CARGO_BIN_EXE_jellybox"))
        .arg("--unknown")
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
}

#[cfg(all(feature = "gui", target_os = "linux"))]
#[test]
fn missing_local_video_returns_an_error_without_a_display() {
    let output = Command::new(env!("CARGO_BIN_EXE_jellybox"))
        .args([
            "--gui",
            "--test-video",
            "/jellybox-missing-cli-test-file.mp4",
        ])
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("Testdatei"));
}
