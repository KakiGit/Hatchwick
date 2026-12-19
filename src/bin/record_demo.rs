use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

fn main() -> ExitCode {
    let out = env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("target/demo-frames"));
    match termagotchi::recorder::capture(&out) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("record-demo: {error}");
            ExitCode::FAILURE
        }
    }
}
