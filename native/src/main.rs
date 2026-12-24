use std::process::ExitCode;

use ozma_native::app::{run, LevelRequest, Options};

const HELP: &str = "Ozma Native — Rift Station and imported 3D levels

USAGE: ozma-native [OPTIONS] [LEVEL]
       ozma-native archives FILE...
       ozma-native inspect FILE   Map compatibility JSON; no gameplay
       ozma-native assets-wad FILE

OPTIONS:
  --editor                Inspect and edit an imported level (F5 Play / Stop)
  --overlay PATH          Load an editor overlay or save it with F6
  --save PATH             F7 checkpoint slot; --smoke writes at its final frame
  --resume PATH           Restore a checkpoint on launch; F9 reloads the slot
  --sector-wad FILE MAP    Play an imported classic sector map (Relay Lock fixture)
  --bsp FILE              Play an imported Quake BSP29 map (Parallax fixture)
  --bsp-pak FILE ENTRY    Play a BSP29 entry inside a PAK archive
  --capture PATH          Write a native offscreen PPM frame and exit
  --benchmark-frames N    Measure N offscreen 1080p frames + readback
  --smoke N               Exercise the real native window for N frames, then exit
  --mute                  Start with synthesized audio muted (M toggles it)
  --seed N                Deterministic u64 simulation seed
  -h, --help              Show this help

CONTROLS: mouse look; WASD move; ←/→ turn; Shift sprint; Space jump;
          left click fire; E use / interact; P pause; R restart; M mute;
          Ctrl+Q quit. Right click also jumps. Escape pauses via focus release.

Original level fixtures are CC0 and live in native/fixtures/. Open a locally
authorised WAD/BSP for inspection/play; no commercial assets are bundled.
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
    if args.first().is_some_and(|s| s == "inspect") {
        if args.len() != 2 {
            eprintln!("usage: ozma-native inspect FILE");
            return ExitCode::from(2);
        }
        return match ozma_native::compat::inspect(std::path::Path::new(&args[1])) {
            Ok(rows) => {
                println!("{}", serde_json::to_string(&rows).unwrap());
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("inspect: {e}");
                ExitCode::from(2)
            }
        };
    }
    if args.first().map(String::as_str) == Some("archives") {
        return match archive_cli(&args[1..]) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("archives: {error}");
                ExitCode::from(2)
            }
        };
    }
    if args.first().map(String::as_str) == Some("assets-wad") {
        return match assets_wad_cli(&args[1..]) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("assets-wad: {error}");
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
            "--editor" => options.editor = true,
            "--save" | "--resume" => {
                let flag = &args[index];
                index += 1;
                let Some(path) = args.get(index) else {
                    eprintln!("missing path for {flag}");
                    return ExitCode::from(2);
                };
                if flag == "--save" {
                    options.save = Some(path.into());
                } else {
                    options.resume = Some(path.into());
                }
            }
            "--overlay" => {
                index += 1;
                let Some(path) = args.get(index) else {
                    eprintln!("missing overlay file path");
                    return ExitCode::from(2);
                };
                options.overlay = Some(path.into());
            }
            "--sector-wad" => {
                let path = match value::<String>(&args, &mut index, "--sector-wad") {
                    Ok(v) => v,
                    Err(e) => {
                        eprintln!("{e}");
                        return ExitCode::from(2);
                    }
                };
                let map = match value::<String>(&args, &mut index, "--sector-wad MAP") {
                    Ok(v) => v,
                    Err(e) => {
                        eprintln!("{e}");
                        return ExitCode::from(2);
                    }
                };
                options.level = Some(LevelRequest::SectorWad { path, map });
            }
            "--bsp" => {
                let path = match value::<String>(&args, &mut index, "--bsp") {
                    Ok(v) => v,
                    Err(e) => {
                        eprintln!("{e}");
                        return ExitCode::from(2);
                    }
                };
                options.level = Some(LevelRequest::BspFile { path });
            }
            "--bsp-pak" => {
                let path = match value::<String>(&args, &mut index, "--bsp-pak") {
                    Ok(v) => v,
                    Err(e) => {
                        eprintln!("{e}");
                        return ExitCode::from(2);
                    }
                };
                let entry = match value::<String>(&args, &mut index, "--bsp-pak ENTRY") {
                    Ok(v) => v,
                    Err(e) => {
                        eprintln!("{e}");
                        return ExitCode::from(2);
                    }
                };
                options.level = Some(LevelRequest::BspPak { path, entry });
            }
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

fn assets_wad_cli(paths: &[String]) -> Result<(), String> {
    let path = paths.first().ok_or("supply one local WAD path")?;
    if paths.len() != 1 {
        return Err("supply exactly one local WAD path".into());
    }
    let archive = ozma_native::archive::Archive::open(path).map_err(|error| error.to_string())?;
    let assets = ozma_native::doom_assets::DoomAssets::from_archive(&archive)
        .map_err(|error| error.to_string())?;
    let names: Vec<&str> = assets.texture_names().collect();
    let sprites: Vec<&str> = assets.sprite_names().collect();
    let sounds: Vec<&str> = assets.sound_names().collect();
    println!(
        "{}",
        serde_json::json!({
            "palettes": 14,
            "patches": assets.patches().len(),
            "textures": names.len(),
            "texture_sample": names.iter().take(4).collect::<Vec<_>>(),
            "sprites": sprites.len(),
            "sprite_sample": sprites.iter().take(4).collect::<Vec<_>>(),
            "sounds": sounds.len(),
            "sound_sample": sounds.iter().take(4).collect::<Vec<_>>(),
        })
    );
    Ok(())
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
