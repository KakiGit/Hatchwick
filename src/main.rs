use std::env;
use std::error::Error;
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Duration;

use hatchwick::app::{App, Mode};
use hatchwick::clock::{Delta, Ticker, seed_from_clock, unix_now};
use hatchwick::store::Store;
use hatchwick::terminal::{InputEvent, Terminal};

const USAGE: &str = "\
HATCHWICK - a cozy pixel companion that lives in your terminal

USAGE:
    hatchwick [--save <PATH>]

OPTIONS:
    --save <PATH>    Use a specific save file
    -h, --help       Show this help
    -V, --version    Show the version

ENVIRONMENT:
    HATCHWICK_SAVE          Save file path when --save is not given
    XDG_DATA_HOME           Base for the default save location
    NO_COLOR                Disable colors
    HATCHWICK_GPU=0         Force the CPU 3D renderer (default: auto GPU)
    HATCHWICK_REDUCED_MOTION  Calm the ambient animations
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
            eprintln!("hatchwick: {error}\n\n{USAGE}");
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
                    eprintln!("hatchwick: {error}");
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
    let mut ticker = Ticker::new();

    {
        let mut terminal = Terminal::enter()?;
        app.set_reliable_release(terminal.keyboard_enhanced());
        loop {
            apply_delta(&mut app, ticker.sample(), unix_now());
            if app.should_quit() {
                break;
            }
            terminal.draw(&app)?;

            let mut wait = poll_timeout(app.mode());
            while let Some(input) = terminal.read_event(wait)? {
                match input {
                    InputEvent::Key(key) => app.handle_key(key, unix_now()),
                    InputEvent::Mouse(mouse) => {
                        let (width, height) = terminal.size()?;
                        app.handle_mouse(mouse, width, height, unix_now());
                    }
                    InputEvent::Redraw => {}
                }
                wait = Duration::ZERO;
                if app.should_quit() {
                    break;
                }
            }
            if app.should_quit() {
                break;
            }
        }
    }

    if let Some(warning) = app.exit_warning() {
        eprintln!("hatchwick: {warning}");
    }
    Ok(())
}

fn apply_delta(app: &mut App, delta: Delta, now: u64) {
    match delta {
        Delta::Active(elapsed) => app.tick(elapsed.as_secs_f64(), now),
        Delta::Away(elapsed) => app.tick_away(elapsed.as_secs_f64(), now),
    }
}

fn poll_timeout(mode: Mode) -> Duration {
    if matches!(mode, Mode::MiniGame | Mode::Battle | Mode::Studio) {
        Duration::from_millis(16)
    } else {
        Duration::from_millis(50)
    }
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
