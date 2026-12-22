use ozma_native::types::PlayerInput;
use std::{fs, path::Path};

pub struct InputTrace {
    pub dt: f32,
    pub inputs: Vec<PlayerInput>,
}

fn parse_flag(raw: &str, line: usize, field: &str) -> bool {
    match raw {
        "0" => false,
        "1" => true,
        other => panic!("trace line {line}: {field} must be 0 or 1, got {other:?}"),
    }
}

fn parse_f32(raw: &str, line: usize, field: &str) -> f32 {
    let value = raw
        .parse::<f32>()
        .unwrap_or_else(|_| panic!("trace line {line}: invalid {field} {raw:?}"));
    assert!(value.is_finite(), "trace line {line}: non-finite {field}");
    value
}

/// Load a fixed recorded input trace. The format is checked, including the
/// declared tick count, so a truncated or edited trace cannot silently pass.
pub fn load_trace(path: &Path) -> InputTrace {
    let text = fs::read_to_string(path)
        .unwrap_or_else(|error| panic!("cannot read trace {}: {error}", path.display()));
    let mut header = None;
    let mut inputs = Vec::new();
    for (index, raw_line) in text.lines().enumerate() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let line_no = index + 1;
        let fields: Vec<&str> = line.split_whitespace().collect();
        if fields.first() == Some(&"OZMA-TRACE") {
            assert!(header.is_none(), "trace line {line_no}: duplicate header");
            assert_eq!(fields.len(), 4, "trace line {line_no}: header fields");
            assert_eq!(fields[1], "1", "trace line {line_no}: unsupported version");
            let rate = fields[2]
                .parse::<u32>()
                .unwrap_or_else(|_| panic!("trace line {line_no}: invalid rate"));
            assert_eq!(rate, 60, "trace line {line_no}: expected 60 Hz");
            let count = fields[3]
                .parse::<usize>()
                .unwrap_or_else(|_| panic!("trace line {line_no}: invalid count"));
            header = Some(count);
            continue;
        }
        assert_eq!(fields.len(), 9, "trace line {line_no}: expected 9 fields");
        inputs.push(PlayerInput {
            move_x: parse_f32(fields[0], line_no, "move_x"),
            move_z: parse_f32(fields[1], line_no, "move_z"),
            turn: parse_f32(fields[2], line_no, "turn"),
            look_dx: parse_f32(fields[3], line_no, "look_dx"),
            look_dy: parse_f32(fields[4], line_no, "look_dy"),
            fire: parse_flag(fields[5], line_no, "fire"),
            jump: parse_flag(fields[6], line_no, "jump"),
            interact: parse_flag(fields[7], line_no, "interact"),
            sprint: parse_flag(fields[8], line_no, "sprint"),
        });
    }
    let expected = header.expect("trace header");
    assert_eq!(inputs.len(), expected, "trace tick count mismatch");
    assert!(expected > 0, "empty trace");
    InputTrace {
        dt: 1.0 / 60.0,
        inputs,
    }
}
