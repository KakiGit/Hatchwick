use std::env;
use std::error::Error;
use std::path::PathBuf;
use std::process::ExitCode;

use termagotchi::app::App;
use termagotchi::clock::{seed_from_clock, unix_now};
use termagotchi::store::Store;
use termforge::Engine;

const USAGE: &str = "\
TERMAGOTCHI - a cozy pixel companion that lives in your terminal

USAGE:
    termagotchi [--save <PATH>]

OPTIONS:
    --save <PATH>    Use a specific save file
    -h, --help       Show this help
    -V, --version    Show the version

ENVIRONMENT:
    TERMAGOTCHI_SAVE           Save file path when --save is not given
    XDG_DATA_HOME              Base for the default save location
    NO_COLOR                   Disable colors
    TERMFORGE_GPU=0            Force the CPU renderer (default: auto GPU)
    TERMFORGE_RESOLUTION=half  Use classic half-block cells (default: HD 2×2)
    TERMFORGE_GRAPHICS=cell    Disable Kitty graphics (auto in Ghostty/Kitty/WezTerm)
    TERMFORGE_DEBUG=1          Start with the F3 engine debug overlay visible
    TERMFORGE_LOG=1|<PATH>     Write engine diagnostics (startup, backend, exit stats)
    TERMAGOTCHI_REDUCED_MOTION Calm the ambient animations
";

#[derive(Debug, PartialEq, Eq)]
enum Command {
    Run(Option<PathBuf>),
    Help,
    Version,
}

fn main() -> ExitCode {
    let command = match parse_args(env::args().skip(1)) {
        Ok(command) => command,
        Err(error) => {
            eprintln!("termagotchi: {error}\n\n{USAGE}");
            return ExitCode::from(2);
        }
    };

    match command {
        Command::Help => {
            print!("{USAGE}");
            ExitCode::SUCCESS
        }
        Command::Version => {
            println!("{} {}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        Command::Run(save_path) => {
            let store = save_path.map_or_else(Store::from_env, Store::new);
            match run(store) {
                Ok(()) => ExitCode::SUCCESS,
                Err(error) => {
                    eprintln!("termagotchi: {error}");
                    ExitCode::FAILURE
                }
            }
        }
    }
}

fn parse_args(mut args: impl Iterator<Item = String>) -> Result<Command, String> {
    let mut save_path = None;

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-h" | "--help" => return Ok(Command::Help),
            "-V" | "--version" => return Ok(Command::Version),
            "--save" => {
                let path = args
                    .next()
                    .ok_or_else(|| "--save needs a path".to_string())?;
                if path.is_empty() {
                    return Err("--save needs a non-empty path".to_string());
                }
                save_path = Some(PathBuf::from(path));
            }
            other => return Err(format!("unknown argument: {other}")),
        }
    }
    Ok(Command::Run(save_path))
}

fn run(store: Store) -> Result<(), Box<dyn Error>> {
    let now = unix_now();
    let mut app = App::new(store, now, seed_from_clock(now));

    let result = {
        // Engine startup selects the single resolution mode and GPU/CPU
        // backend; the game runs on top of the engine loop.
        let mut engine = Engine::start()?;
        engine.run_game(&mut app)
    };
    result?;

    if let Some(warning) = app.exit_warning() {
        eprintln!("termagotchi: {warning}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> Result<Command, String> {
        parse_args(args.iter().map(|arg| (*arg).to_string()))
    }

    #[test]
    fn no_arguments_runs_with_the_default_store() {
        assert_eq!(parse(&[]), Ok(Command::Run(None)));
    }

    #[test]
    fn save_flag_selects_a_path() {
        assert_eq!(
            parse(&["--save", "pet.save"]),
            Ok(Command::Run(Some(PathBuf::from("pet.save"))))
        );
    }

    #[test]
    fn help_and_version_are_recognized() {
        assert_eq!(parse(&["--help"]), Ok(Command::Help));
        assert_eq!(parse(&["-h"]), Ok(Command::Help));
        assert_eq!(parse(&["--version"]), Ok(Command::Version));
        assert_eq!(parse(&["-V"]), Ok(Command::Version));
    }

    #[test]
    fn bad_arguments_are_rejected() {
        assert!(parse(&["--wat"]).is_err());
        assert!(parse(&["--save"]).is_err());
        assert!(parse(&["--save", ""]).is_err());
    }
}
