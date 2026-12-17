use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

fn main() -> ExitCode {
    let mut args = env::args().skip(1);
    let out = args
        .next()
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("target/demo-frames"));
    if args.next().is_some() {
        eprintln!("usage: record-demo [OUTPUT_DIR]");
        return ExitCode::from(2);
    }
    match hatchwick::recorder::capture(&out) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("record-demo: {error}");
            ExitCode::FAILURE
        }
    }
}
