use std::{env, io, process::ExitCode};

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args
        .first()
        .is_some_and(|arg| arg == "--gui" || arg == "--gui-window")
    {
        #[cfg(all(feature = "gui", target_os = "linux"))]
        {
            if args[0] == "--gui" {
                eprintln!("{} | M1-Grafiktest", jellybox::version_label());
            }
            return match jellybox::gui::command_line(&args) {
                Ok(()) => ExitCode::SUCCESS,
                Err(error) => {
                    eprintln!("Grafiktest fehlgeschlagen: {error}");
                    ExitCode::FAILURE
                }
            };
        }
        #[cfg(not(all(feature = "gui", target_os = "linux")))]
        {
            eprintln!("Grafikmodus auf Linux mit --features gui bauen.");
            return ExitCode::FAILURE;
        }
    }
    match args.as_slice() {
        [arg] if arg == "--version" => println!("{}", jellybox::version_label()),
        [arg] if arg == "--demo" => {
            if let Err(error) = jellybox::text_demo::run(io::stdin().lock(), io::stdout().lock()) {
                eprintln!("Textdemo fehlgeschlagen: {error}");
                return ExitCode::FAILURE;
            }
        }
        [] => println!(
            "{}\nStart: jellybox --demo\nVersion: jellybox --version",
            jellybox::version_label()
        ),
        [arg] if arg == "--help" || arg == "-h" => {
            println!("Start: jellybox --demo\nGrafiktest: jellybox --gui --test-video DATEI\nVersion: jellybox --version")
        }
        _ => {
            eprintln!("Unbekannte Option. Hilfe: jellybox --help");
            return ExitCode::from(2);
        }
    }
    ExitCode::SUCCESS
}
