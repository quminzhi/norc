//! Forward Cargo aliases without invoking a shell or interpreting user input.
use std::{env, path::Path, process::Command, process::ExitCode};

fn main() -> ExitCode {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut args = env::args_os().skip(1);
    let mut python = Command::new("python3");
    let mut cargo = Command::new(env::var_os("CARGO").unwrap_or_else(|| "cargo".into()));
    let mut action = args.next().and_then(|s| s.into_string().ok());
    if action.as_deref() == Some("debug") {
        cargo.args(["--config", ".cargo/lldb.toml"]);
        action = args.next().and_then(|s| s.into_string().ok());
        if !matches!(action.as_deref(), Some("lc" | "sol" | "example")) {
            eprintln!(
                "Usage: cargo debug <lc|sol> pNNNN [test filter] or cargo debug example NAME"
            );
            return ExitCode::from(2);
        }
    }
    let command = match action.as_deref() {
        Some("lc") => cargo.arg("lc"),
        Some("example") => cargo.args(["run", "--example"]),
        Some("sol") => {
            let Some(key) = args.next().and_then(|s| s.into_string().ok()) else {
                eprintln!("Usage: cargo sol pNNNN [test filter]");
                return ExitCode::from(2);
            };
            if key.len() != 5
                || !key.starts_with('p')
                || !key[1..].bytes().all(|b| b.is_ascii_digit())
                || !root.join(format!("solutions/{key}.rs")).is_file()
            {
                eprintln!("Unknown problem {key:?}. Use a name such as p0001.");
                return ExitCode::from(2);
            }
            cargo.env("NORC_REFERENCE", key).args([
                "test",
                "--features",
                "reference",
                "--test",
                "aggregate",
            ]);
            // A feature or target override could run the entire suite instead.
            for arg in args.by_ref() {
                if arg == "--" {
                    cargo.arg(arg);
                    break;
                }
                let flag = arg.to_string_lossy();
                if flag.starts_with('-')
                    && !matches!(
                        flag.as_ref(),
                        "-q" | "--quiet"
                            | "-r"
                            | "--release"
                            | "--locked"
                            | "--offline"
                            | "--frozen"
                            | "--no-run"
                    )
                {
                    eprintln!("Unsupported cargo sol option {flag}. Pass test options after --.");
                    return ExitCode::from(2);
                }
                cargo.arg(arg);
            }
            &mut cargo
        }
        Some("exercise") => python.arg("tools/new.py"),
        Some("export") => python.arg("tools/export.py"),
        Some("errors") => python.arg("tools/errors.py"),
        Some("doctor") => python.arg("tools/doctor.py"),
        Some("ci") => python.arg("tools/ci.py"),
        Some(cmd @ ("progress" | "next" | "done" | "review" | "stats")) => {
            python.arg("tools/progress.py").arg(cmd)
        }
        _ => {
            eprintln!("See README.md for available Cargo study commands.");
            return ExitCode::from(2);
        }
    };
    match command.current_dir(root).args(args).status() {
        Ok(status) => ExitCode::from(status.code().unwrap_or(1) as u8),
        Err(error) => {
            eprintln!("Could not run {:?} ({error})", command.get_program());
            ExitCode::FAILURE
        }
    }
}
