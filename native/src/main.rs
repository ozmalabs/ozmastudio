use std::process::ExitCode;

use ozma_native::app::{run, Options};

const HELP: &str = "Ozma Native — Rift Station

USAGE: ozma-native [OPTIONS]
       ozma-native archives FILE...

OPTIONS:
  --capture PATH           Write a native offscreen PPM frame and exit
  --benchmark-frames N     Measure N offscreen 1080p frames + readback
  --smoke N                Exercise the real native window for N frames, then exit
  --mute                   Start with synthesized audio muted (M toggles it)
  --seed N                 Deterministic u64 simulation seed
  -h, --help               Show this help

CONTROLS: mouse look; WASD move; ←/→ turn; Shift sprint; Space jump;
          left click fire; E use lift switch; P pause; R restart; M mute;
          Ctrl+Q quit. Right click also jumps. Escape pauses via focus release.
";

fn value<T: std::str::FromStr>(
    args: &[String],
    index: &mut usize,
    name: &str,
) -> Result<T, String> {
    *index += 1;
    args.get(*index)
        .ok_or_else(|| format!("missing value for {name}"))?
        .parse()
        .map_err(|_| format!("invalid value for {name}"))
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("archives") {
        return match archive_cli(&args[1..]) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("archives: {error}");
                ExitCode::from(2)
            }
        };
    }
    let mut options = Options::default();
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "-h" | "--help" => {
                print!("{HELP}");
                return ExitCode::SUCCESS;
            }
            "--mute" => options.mute = true,
            "--capture" => {
                options.capture = Some(match value(&args, &mut index, "--capture") {
                    Ok(v) => v,
                    Err(e) => {
                        eprintln!("{e}");
                        return ExitCode::from(2);
                    }
                })
            }
            "--benchmark-frames" => {
                options.benchmark_frames =
                    Some(match value(&args, &mut index, "--benchmark-frames") {
                        Ok(v) => v,
                        Err(e) => {
                            eprintln!("{e}");
                            return ExitCode::from(2);
                        }
                    })
            }
            "--smoke" => {
                options.smoke = Some(match value(&args, &mut index, "--smoke") {
                    Ok(v) => v,
                    Err(e) => {
                        eprintln!("{e}");
                        return ExitCode::from(2);
                    }
                })
            }
            "--seed" => {
                options.seed = match value(&args, &mut index, "--seed") {
                    Ok(v) => v,
                    Err(e) => {
                        eprintln!("{e}");
                        return ExitCode::from(2);
                    }
                }
            }
            other => {
                eprintln!("unknown option {other}\n\n{HELP}");
                return ExitCode::from(2);
            }
        }
        index += 1;
    }
    match run(options) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("ozma-native: {error}");
            ExitCode::from(1)
        }
    }
}

fn archive_cli(paths: &[String]) -> Result<(), String> {
    if paths.is_empty() {
        return Err("supply one or more local WAD, WAD2 or PAK files".into());
    }
    let archives = paths
        .iter()
        .map(|path| {
            ozma_native::archive::Archive::open(path).map_err(|error| format!("{path}: {error}"))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let summaries = archives
        .iter()
        .map(|archive| archive.summary())
        .collect::<Vec<_>>();
    let mounts = ozma_native::archive::resolve_mounts(&archives);
    println!(
        "{}",
        serde_json::to_string(&serde_json::json!({
            "archives": summaries,
            "mounts": mounts,
            "note": "Catalogue inspection only. WAD2 is a resource container, not a playable level."
        }))
        .map_err(|error| error.to_string())?
    );
    Ok(())
}
