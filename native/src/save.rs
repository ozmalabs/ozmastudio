//! Versioned, bounded gameplay checkpoints.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs::{self, OpenOptions};
use std::io::{Read, Write};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

pub const MAX_TICKS: usize = 216_000;
const VERSION: u32 = 1;
const TICK_HZ: u32 = 60;
const MAX_BYTES: u64 = 64 * 1024 * 1024;
static TEMP_ID: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Debug, PartialEq)]
pub struct Checkpoint {
    pub content: String,
    pub rules: String,
    pub seed: u64,
    pub inputs: Vec<crate::types::PlayerInput>,
    pub state: String,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Document {
    version: u32,
    tick_hz: u32,
    content: String,
    rules: String,
    seed: u64,
    inputs: Vec<crate::types::PlayerInput>,
    state: String,
    digest: String,
}

impl Checkpoint {
    pub fn write(&self, path: &Path) -> Result<(), String> {
        validate_digest(&self.content, "content")?;
        validate_digest(&self.rules, "rules")?;
        validate_digest(&self.state, "state")?;
        validate_inputs(&self.inputs)?;
        let doc = Document {
            version: VERSION,
            tick_hz: TICK_HZ,
            content: self.content.clone(),
            rules: self.rules.clone(),
            seed: self.seed,
            inputs: self.inputs.clone(),
            state: self.state.clone(),
            digest: String::new(),
        };
        let mut doc = doc;
        doc.digest = doc_digest(&doc)?;
        let bytes = serde_json::to_vec(&doc).map_err(|e| e.to_string())?;
        if bytes.len() as u64 > MAX_BYTES {
            return Err("checkpoint exceeds size limit".into());
        }

        // A slot can replace only a valid save for the same content and rules.
        let replacing = match fs::symlink_metadata(path) {
            Ok(_) => {
                Self::read(path, &self.content, &self.rules)?;
                true
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => false,
            Err(e) => return Err(e.to_string()),
        };
        let parent = path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        let name = path
            .file_name()
            .ok_or("invalid checkpoint path")?
            .to_string_lossy();
        for _ in 0..32 {
            let id = TEMP_ID.fetch_add(1, Ordering::Relaxed);
            let temp = parent.join(format!(".{name}.{}.{}.tmp", std::process::id(), id));
            let opened = OpenOptions::new().write(true).create_new(true).open(&temp);
            let mut file = match opened {
                Ok(f) => f,
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(e.to_string()),
            };
            let result = (|| -> Result<(), String> {
                file.write_all(&bytes).map_err(|e| e.to_string())?;
                file.sync_all().map_err(|e| e.to_string())?;
                if replacing {
                    fs::rename(&temp, path).map_err(|e| e.to_string())?;
                } else {
                    fs::hard_link(&temp, path).map_err(|e| e.to_string())?;
                    fs::remove_file(&temp).map_err(|e| e.to_string())?;
                }
                Ok(())
            })();
            if result.is_err() {
                let _ = fs::remove_file(&temp);
            }
            return result;
        }
        Err("could not allocate temporary checkpoint file".into())
    }

    pub fn read(path: &Path, content: &str, rules: &str) -> Result<Self, String> {
        validate_digest(content, "content")?;
        validate_digest(rules, "rules")?;
        let meta = fs::symlink_metadata(path).map_err(|e| e.to_string())?;
        if meta.file_type().is_symlink() || !meta.is_file() {
            return Err("checkpoint is not a regular file".into());
        }
        if meta.len() > MAX_BYTES {
            return Err("checkpoint exceeds size limit".into());
        }
        let file = OpenOptions::new()
            .read(true)
            .open(path)
            .map_err(|e| e.to_string())?;
        let mut bytes = Vec::with_capacity(meta.len() as usize);
        file.take(MAX_BYTES + 1)
            .read_to_end(&mut bytes)
            .map_err(|e| e.to_string())?;
        if bytes.len() as u64 > MAX_BYTES {
            return Err("checkpoint exceeds size limit".into());
        }
        let doc: Document =
            serde_json::from_slice(&bytes).map_err(|e| format!("invalid checkpoint JSON: {e}"))?;
        if doc.version != VERSION {
            return Err("unsupported checkpoint version".into());
        }
        if doc.tick_hz != TICK_HZ {
            return Err("unsupported checkpoint tick rate".into());
        }
        validate_digest(&doc.content, "content")?;
        validate_digest(&doc.rules, "rules")?;
        validate_digest(&doc.state, "state")?;
        validate_inputs(&doc.inputs)?;
        if doc.content != content {
            return Err("checkpoint content mismatch".into());
        }
        if doc.rules != rules {
            return Err("checkpoint rules mismatch".into());
        }
        let actual = doc_digest(&doc)?;
        if !constant_time_eq(actual.as_bytes(), doc.digest.as_bytes()) {
            return Err("checkpoint integrity check failed".into());
        }
        Ok(Self {
            content: doc.content,
            rules: doc.rules,
            seed: doc.seed,
            inputs: doc.inputs,
            state: doc.state,
        })
    }
}

fn validate_digest(s: &str, label: &str) -> Result<(), String> {
    if s.len() != 64
        || !s
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        return Err(format!(
            "{label} digest must be 64 lowercase hexadecimal characters"
        ));
    }
    Ok(())
}

fn validate_inputs(inputs: &[crate::types::PlayerInput]) -> Result<(), String> {
    if inputs.len() > MAX_TICKS {
        return Err("checkpoint input count exceeds limit".into());
    }
    for input in inputs {
        let clean = input.sanitized();
        if *input != clean
            || [
                input.move_x,
                input.move_z,
                input.turn,
                input.look_dx,
                input.look_dy,
            ]
            .iter()
            .any(|v| !v.is_finite())
        {
            return Err("checkpoint contains non-canonical input".into());
        }
    }
    Ok(())
}

fn doc_digest(doc: &Document) -> Result<String, String> {
    #[derive(Serialize)]
    struct Body<'a> {
        version: u32,
        tick_hz: u32,
        content: &'a str,
        rules: &'a str,
        seed: u64,
        inputs: &'a [crate::types::PlayerInput],
        state: &'a str,
    }
    let body = Body {
        version: doc.version,
        tick_hz: doc.tick_hz,
        content: &doc.content,
        rules: &doc.rules,
        seed: doc.seed,
        inputs: &doc.inputs,
        state: &doc.state,
    };
    let bytes = serde_json::to_vec(&body).map_err(|e| e.to_string())?;
    Ok(hex(&Sha256::digest(bytes)))
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    a.iter().zip(b).fold(0u8, |diff, (x, y)| diff | (x ^ y)) == 0
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};
    fn path(tag: &str) -> std::path::PathBuf {
        std::env::temp_dir().join(format!(
            "ozma-checkpoint-{tag}-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ))
    }
    fn sample() -> Checkpoint {
        Checkpoint {
            content: "a".repeat(64),
            rules: "b".repeat(64),
            seed: 42,
            inputs: vec![crate::types::PlayerInput {
                fire: true,
                ..Default::default()
            }],
            state: "c".repeat(64),
        }
    }
    #[test]
    fn round_trip_and_compatible_overwrite_only() {
        let p = path("roundtrip");
        let c = sample();
        c.write(&p).unwrap();
        assert_eq!(Checkpoint::read(&p, &c.content, &c.rules).unwrap(), c);
        let mut updated = c.clone();
        updated.seed = 99;
        updated.write(&p).unwrap();
        let mut unrelated = c.clone();
        unrelated.content = "f".repeat(64);
        assert!(unrelated.write(&p).is_err());
        assert_eq!(Checkpoint::read(&p, &c.content, &c.rules).unwrap(), updated);
        fs::remove_file(p).unwrap();
    }
    #[test]
    fn rejects_corruption_truncation_version_and_mismatches() {
        let p = path("bad");
        let c = sample();
        c.write(&p).unwrap();
        assert!(Checkpoint::read(&p, &"d".repeat(64), &c.rules).is_err());
        assert!(Checkpoint::read(&p, &c.content, &"e".repeat(64)).is_err());
        let original = fs::read(&p).unwrap();
        let mut bad: serde_json::Value = serde_json::from_slice(&original).unwrap();
        bad["version"] = 2.into();
        fs::write(&p, bad.to_string()).unwrap();
        assert!(Checkpoint::read(&p, &c.content, &c.rules).is_err());
        fs::write(&p, &original[..original.len() / 2]).unwrap();
        assert!(Checkpoint::read(&p, &c.content, &c.rules).is_err());
        let mut changed = original;
        let i = changed.iter().position(|b| *b == b'4').unwrap();
        changed[i] = b'5';
        fs::write(&p, changed).unwrap();
        assert!(Checkpoint::read(&p, &c.content, &c.rules).is_err());
        fs::remove_file(p).unwrap();
    }
    #[test]
    fn rejects_oversize_and_noncanonical_input_and_preserves_unrelated_target() {
        let p = path("safe");
        fs::write(&p, b"not a checkpoint").unwrap();
        assert!(sample().write(&p).is_err());
        assert_eq!(fs::read(&p).unwrap(), b"not a checkpoint");
        fs::remove_file(p).unwrap();
        let mut c = sample();
        c.inputs.push(crate::types::PlayerInput {
            move_x: 4.0,
            ..Default::default()
        });
        assert!(c.write(&path("invalid-input")).is_err());
        let p = path("oversize");
        fs::write(&p, vec![0u8; MAX_BYTES as usize + 1]).unwrap();
        assert!(Checkpoint::read(&p, &"a".repeat(64), &"b".repeat(64)).is_err());
        fs::remove_file(p).unwrap();
    }
    #[cfg(unix)]
    #[test]
    fn refuses_symlink_target() {
        use std::os::unix::fs::symlink;
        let target = path("symlink-target");
        let link = path("symlink");
        fs::write(&target, b"keep").unwrap();
        symlink(&target, &link).unwrap();
        assert!(sample().write(&link).is_err());
        assert_eq!(fs::read(&target).unwrap(), b"keep");
        fs::remove_file(link).unwrap();
        fs::remove_file(target).unwrap();
    }
}
