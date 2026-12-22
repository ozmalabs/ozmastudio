use ozma_native::audio::AudioEngine;

#[test]
fn engine_api_is_safe_without_an_output_device() {
    let mut audio = AudioEngine::new();
    audio.set_muted(true);
    audio.set_muted(false);
    assert_eq!(audio.enabled(), audio.device_name().is_some());
}
