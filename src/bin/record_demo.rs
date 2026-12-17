use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

fn main() -> ExitCode {
    let mut args = env::args().skip(1).peekable();
    let mut battle = false;
    if args.peek().is_some_and(|arg| arg == "--battle") {
        battle = true;
        args.next();
    }
    let out = args.next().map(PathBuf::from).unwrap_or_else(|| {
        PathBuf::from(if battle {
            "target/battle-frames"
        } else {
            "target/demo-frames"
        })
    });
    if args.next().is_some() {
        eprintln!("usage: record-demo [--battle] [OUTPUT_DIR]");
        return ExitCode::from(2);
    }
    let result = if battle {
        hatchwick::recorder::capture_battle(&out)
    } else {
        hatchwick::recorder::capture(&out)
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("record-demo: {error}");
            ExitCode::FAILURE
        }
    }
}
