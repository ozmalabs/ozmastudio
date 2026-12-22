//! Small, original synthesized game-audio engine. The callback only uses `try_lock`,
//! so a busy control thread can never stall the audio device.
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::sync::{Arc, Mutex};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SoundEvent {
    Shot,
    Hit,
    Pickup,
    Switch,
    Lift,
    EnemyHit,
    PlayerHurt,
    Exit,
}

const RATE: f32 = 48_000.0;
const VOICES: usize = 16;

#[derive(Clone, Copy)]
struct Voice {
    event: SoundEvent,
    age: u32,
    phase: f32,
    seed: u32,
    pan: f32,
    gain: f32,
}
impl Voice {
    const EMPTY: Self = Self {
        event: SoundEvent::Shot,
        age: u32::MAX,
        phase: 0.0,
        seed: 1,
        pan: 0.0,
        gain: 0.0,
    };
}

#[derive(Clone)]
struct Mixer {
    voices: [Voice; VOICES],
    muted: bool,
}
impl Mixer {
    fn new() -> Self {
        Self {
            voices: [Voice::EMPTY; VOICES],
            muted: false,
        }
    }
    fn trigger(&mut self, event: SoundEvent) {
        self.trigger_at(event, 0.0, 1.0);
    }
    fn trigger_at(&mut self, event: SoundEvent, pan: f32, gain: f32) {
        let slot = self
            .voices
            .iter()
            .position(|v| v.age == u32::MAX)
            .unwrap_or_else(|| {
                self.voices
                    .iter()
                    .enumerate()
                    .max_by_key(|(_, v)| v.age)
                    .map(|(i, _)| i)
                    .unwrap_or(0)
            });
        self.voices[slot] = Voice {
            event,
            age: 0,
            phase: 0.0,
            seed: 0x9e37_79b9 ^ (event as u32).wrapping_mul(0x85eb_ca6b),
            pan: if pan.is_finite() {
                pan.clamp(-1.0, 1.0)
            } else {
                0.0
            },
            gain: if gain.is_finite() {
                gain.clamp(0.0, 1.0)
            } else {
                0.0
            },
        };
    }
    fn next_voice(v: &mut Voice) -> f32 {
        if v.age == u32::MAX {
            return 0.0;
        }
        let (dur, start, end, amp, noise) = parameters(v.event);
        if v.age >= dur {
            v.age = u32::MAX;
            return 0.0;
        }
        let t = v.age as f32 / RATE;
        let x = v.age as f32 / dur as f32;
        let env = (1.0 - x).powf(2.0) * (1.0 - (-t * 180.0).exp());
        let f = start + (end - start) * x;
        v.phase = (v.phase + std::f32::consts::TAU * f / RATE) % std::f32::consts::TAU;
        v.seed ^= v.seed << 13;
        v.seed ^= v.seed >> 17;
        v.seed ^= v.seed << 5;
        let n = (v.seed as i32 as f32) / i32::MAX as f32;
        let out = (v.phase.sin() * (1.0 - noise) + n * noise) * env * amp * v.gain;
        v.age += 1;
        out
    }
    #[cfg(test)]
    fn sample(&mut self) -> f32 {
        if self.muted {
            return 0.0;
        }
        let mut out = 0.0;
        for v in &mut self.voices {
            out += Self::next_voice(v);
        }
        (out * 0.55).clamp(-0.95, 0.95)
    }
    /// Equal-power stereo panning; listener-relative pan is supplied by the host.
    fn sample_stereo(&mut self) -> (f32, f32) {
        if self.muted {
            return (0.0, 0.0);
        }
        let (mut left, mut right) = (0.0, 0.0);
        for v in &mut self.voices {
            let pan = v.pan;
            let sample = Self::next_voice(v);
            let angle = (pan + 1.0) * std::f32::consts::FRAC_PI_4;
            left += sample * angle.cos() * std::f32::consts::SQRT_2;
            right += sample * angle.sin() * std::f32::consts::SQRT_2;
        }
        (
            (left * 0.55).clamp(-0.95, 0.95),
            (right * 0.55).clamp(-0.95, 0.95),
        )
    }
}

fn parameters(e: SoundEvent) -> (u32, f32, f32, f32, f32) {
    match e {
        SoundEvent::Shot => (9600, 920.0, 105.0, 0.55, 0.62),
        SoundEvent::Hit => (6500, 430.0, 180.0, 0.42, 0.22),
        SoundEvent::Pickup => (15000, 520.0, 1180.0, 0.38, 0.0),
        SoundEvent::Switch => (8500, 240.0, 410.0, 0.32, 0.10),
        SoundEvent::Lift => (30000, 110.0, 310.0, 0.22, 0.05),
        SoundEvent::EnemyHit => (10500, 310.0, 75.0, 0.4, 0.44),
        SoundEvent::PlayerHurt => (19000, 190.0, 58.0, 0.5, 0.38),
        SoundEvent::Exit => (26000, 380.0, 760.0, 0.32, 0.0),
    }
}

pub struct AudioEngine {
    mixer: Arc<Mutex<Mixer>>,
    stream: Option<cpal::Stream>,
    name: Option<String>,
}
impl AudioEngine {
    /// Attempts the default output device; all platform/device errors result in a silent engine.
    pub fn new() -> Self {
        let mixer = Arc::new(Mutex::new(Mixer::new()));
        let host = cpal::default_host();
        let Some(device) = host.default_output_device() else {
            return Self {
                mixer,
                stream: None,
                name: None,
            };
        };
        let name = device.name().ok();
        let Ok(supported) = device.default_output_config() else {
            return Self {
                mixer,
                stream: None,
                name: None,
            };
        };
        let channels = supported.channels() as usize;
        let config = cpal::StreamConfig {
            channels: channels as u16,
            sample_rate: cpal::SampleRate(RATE as u32),
            buffer_size: cpal::BufferSize::Default,
        };
        let shared = mixer.clone();
        let err = |_e| {};
        let stream = match supported.sample_format() {
            cpal::SampleFormat::F32 => device
                .build_output_stream(
                    &config,
                    move |d: &mut [f32], _| output(d, channels, &shared, |x| x),
                    err,
                    None,
                )
                .ok(),
            cpal::SampleFormat::I16 => device
                .build_output_stream(
                    &config,
                    move |d: &mut [i16], _| {
                        output(d, channels, &shared, |x| (x * i16::MAX as f32) as i16)
                    },
                    err,
                    None,
                )
                .ok(),
            cpal::SampleFormat::U16 => device
                .build_output_stream(
                    &config,
                    move |d: &mut [u16], _| {
                        output(d, channels, &shared, |x| ((x + 1.0) * 32767.5) as u16)
                    },
                    err,
                    None,
                )
                .ok(),
            _ => None,
        };
        let stream = match stream {
            Some(s) if s.play().is_ok() => Some(s),
            _ => None,
        };
        let active_name = if stream.is_some() { name } else { None };
        Self {
            mixer,
            stream,
            name: active_name,
        }
    }
    pub fn play(&mut self, event: SoundEvent) {
        if let Ok(mut m) = self.mixer.try_lock() {
            m.trigger(event);
        }
    }
    /// Play at a host-computed listener-relative pan (-1 left..+1 right) and attenuation.
    pub fn play_at(&mut self, event: SoundEvent, pan: f32, gain: f32) {
        if let Ok(mut m) = self.mixer.try_lock() {
            m.trigger_at(event, pan, gain);
        }
    }
    pub fn set_muted(&mut self, muted: bool) {
        if let Ok(mut m) = self.mixer.try_lock() {
            m.muted = muted;
        }
    }
    pub fn enabled(&self) -> bool {
        self.stream.is_some()
    }
    pub fn device_name(&self) -> Option<String> {
        self.name.clone()
    }
}
impl Default for AudioEngine {
    fn default() -> Self {
        Self::new()
    }
}
fn output<T: Copy>(
    dst: &mut [T],
    channels: usize,
    mixer: &Arc<Mutex<Mixer>>,
    convert: impl Fn(f32) -> T,
) {
    if let Ok(mut m) = mixer.try_lock() {
        for frame in dst.chunks_mut(channels) {
            let (left, right) = m.sample_stereo();
            let mono = (left + right) * 0.5;
            for (c, x) in frame.iter_mut().enumerate() {
                *x = convert(match c {
                    0 => left,
                    1 => right,
                    _ => mono * 0.5,
                });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn synthesis_is_finite_bounded_and_audible() {
        for e in [
            SoundEvent::Shot,
            SoundEvent::Hit,
            SoundEvent::Pickup,
            SoundEvent::Switch,
            SoundEvent::Lift,
            SoundEvent::EnemyHit,
            SoundEvent::PlayerHurt,
            SoundEvent::Exit,
        ] {
            let mut m = Mixer::new();
            m.trigger(e);
            let a: Vec<_> = (0..3000).map(|_| m.sample()).collect();
            assert!(a.iter().all(|x| x.is_finite() && x.abs() <= 0.95));
            assert!(a.iter().any(|x| x.abs() > 0.001), "{e:?}");
        }
    }
    #[test]
    fn mixing_is_limited_and_bounded() {
        let mut m = Mixer::new();
        for _ in 0..40 {
            m.trigger(SoundEvent::Shot);
        }
        for _ in 0..10000 {
            let s = m.sample();
            assert!(s.is_finite() && s.abs() <= 0.95);
        }
    }
    #[test]
    fn mute_is_silent_and_device_failure_is_safe() {
        let mut m = Mixer::new();
        m.trigger(SoundEvent::Exit);
        m.muted = true;
        assert_eq!(m.sample(), 0.0);
        let engine = AudioEngine::new();
        let _ = engine.enabled();
        let _ = engine.device_name();
    }

    #[test]
    fn spatial_pan_and_distance_attenuation_change_output() {
        let mut left = Mixer::new();
        left.trigger_at(SoundEvent::Pickup, -1.0, 1.0);
        let a: Vec<_> = (0..96).map(|_| left.sample_stereo()).collect();
        assert!(a.iter().all(|(l, r)| l.abs() > r.abs() || l.abs() < 1e-5));
        assert!(a.iter().any(|(l, _)| l.abs() > 0.01));

        let mut near = Mixer::new();
        near.trigger_at(SoundEvent::Pickup, 0.0, 1.0);
        let mut far = Mixer::new();
        far.trigger_at(SoundEvent::Pickup, 0.0, 0.1);
        let near_energy: f32 = (0..1000).map(|_| near.sample()).map(|x| x * x).sum();
        let far_energy: f32 = (0..1000).map(|_| far.sample()).map(|x| x * x).sum();
        assert!(near_energy > far_energy * 4.0);
    }
}
