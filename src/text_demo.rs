use crate::{
    app::{App, Screen},
    catalog::demo_servers,
    input::{parse, Command},
    playback::{Event, State},
    version_label,
};
use std::{
    fmt::Write as FmtWrite,
    io::{self, BufRead, Write},
};

pub const HELP: &str =
    "Befehle: hoch/runter, links/rechts, ok, zurueck, playpause, stopp, ende, hilfe, quit";

pub fn render(app: &App) -> String {
    let mut text = String::new();
    match app.screen() {
        Screen::Servers => {
            text.push_str("Server auswählen (fiktive Daten)\n");
            if app.servers().is_empty() {
                text.push_str("Keine Server vorhanden.\n");
            }
            for (index, server) in app.servers().iter().enumerate() {
                writeln!(
                    text,
                    "{} {}",
                    if index == app.server_index() {
                        ">"
                    } else {
                        " "
                    },
                    server.name
                )
                .unwrap();
            }
        }
        Screen::Titles => {
            text.push_str("Titel auswählen\n");
            if let Some(server) = app.server() {
                if server.titles.is_empty() {
                    text.push_str(
                        "Diese Demo-Mediathek ist leer. Mit zurueck zur Serverauswahl.\n",
                    );
                }
                for (index, title) in server.titles.iter().enumerate() {
                    writeln!(
                        text,
                        "{} {}",
                        if index == app.title_index() { ">" } else { " " },
                        title.name
                    )
                    .unwrap();
                }
            }
        }
        Screen::Details => {
            text.push_str("Details\n");
            if let Some(title) = app.title() {
                writeln!(
                    text,
                    "{} · {} · {} Minuten",
                    title.name, title.year, title.minutes
                )
                .unwrap();
                text.push_str("> Abspielen (ok oder playpause)\n");
            }
        }
        Screen::Playback => {
            text.push_str("Simulierte Wiedergabe\n");
            if let Some(title) = app.title() {
                writeln!(text, "{}", title.name).unwrap();
            }
            text.push_str(match app.playback().state() {
                State::Playing => "Läuft\n",
                State::Paused => "Pausiert\n",
                State::Stopped => "Gestoppt\n",
                State::Ended => "Beendet\n",
            });
            if app.controls_visible() {
                text.push_str("> Pause/Fortsetzen (ok), Leiste schließen (zurueck)\n");
            }
        }
    }
    if let Some(event) = app.playback().last_event() {
        let label = match event {
            Event::Started => "Gestartet",
            Event::Paused => "Pausiert",
            Event::Resumed => "Fortgesetzt",
            Event::Stopped => "Manuell gestoppt",
            Event::Ended => "Reguläres Medienende",
        };
        writeln!(text, "Letztes Player-Ereignis: {label}").unwrap();
    }
    text
}

pub fn run(reader: impl BufRead, mut writer: impl Write) -> io::Result<()> {
    let mut app = App::new(demo_servers());
    writeln!(writer, "{} | M0-Textdemo", version_label())?;
    writeln!(writer, "{HELP}")?;
    writeln!(
        writer,
        "Links/rechts bleiben in diesen vertikalen Textlisten ohne Wirkung."
    )?;
    write!(writer, "{}> ", render(&app))?;
    writer.flush()?;
    for line in reader.lines() {
        match parse(&line?) {
            Some(Command::Action(action)) => app.dispatch(action),
            Some(Command::Stop) => app.stop_playback(),
            Some(Command::Ended) => app.media_ended(),
            Some(Command::Quit) => break,
            Some(Command::Help) => writeln!(writer, "{HELP}")?,
            None => writeln!(
                writer,
                "Unbekannter Befehl. Mit hilfe die Befehle anzeigen."
            )?,
        }
        write!(writer, "{}> ", render(&app))?;
        writer.flush()?;
    }
    app.stop_playback();
    writeln!(writer, "Demo beendet.")
}
