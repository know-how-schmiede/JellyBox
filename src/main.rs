use std::{env, io, process::ExitCode};

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    #[cfg(feature = "jellyfin")]
    if args
        .first()
        .is_some_and(|arg| matches!(arg.as_str(), "--jellyfin-discover" | "--jellyfin-check"))
    {
        return match jellyfin_check(&args) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("{error}");
                ExitCode::FAILURE
            }
        };
    }
    if args.first().is_some_and(|arg| arg == "--gui") {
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

#[cfg(feature = "jellyfin")]
fn jellyfin_check(args: &[String]) -> Result<(), String> {
    match args {
        [arg] if arg == "--jellyfin-discover" => {
            for server in jellybox::jellyfin::discover().map_err(|e| e.to_string())? {
                println!("{} | {}", server.name, server.address);
            }
        }
        [arg, url] if arg == "--jellyfin-check" => {
            let client = jellybox::jellyfin::Client::new(url, "jellybox-public-check")
                .map_err(|e| e.to_string())?;
            let info = client.info().map_err(|e| e.to_string())?;
            println!(
                "Jellyfin {} | Quick Connect: {}",
                info.version,
                client.quick_enabled().map_err(|e| e.to_string())?
            );
        }
        _ => return Err("Aufruf: --jellyfin-discover oder --jellyfin-check SERVERADRESSE".into()),
    }
    Ok(())
}
