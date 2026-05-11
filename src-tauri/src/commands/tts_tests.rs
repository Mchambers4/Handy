use super::tts::{apply_tts_settings_update, build_tts_settings_state};
use crate::settings::get_default_settings;

#[test]
fn build_tts_settings_state_preserves_selected_model_from_settings() {
    let mut settings = get_default_settings();
    settings.selected_tts_model = Some("piper-en-us-amy-low".to_string());
    settings.tts_model_unload_timeout = Some(45);

    let state = build_tts_settings_state(&settings);

    assert_eq!(
        state.selected_model_id,
        Some("piper-en-us-amy-low".to_string())
    );
    assert_eq!(state.model_unload_timeout_seconds, Some(45));
}

#[test]
fn get_tts_settings_state_maps_from_app_settings() {
    let mut settings = get_default_settings();
    settings.tts_enabled = true;
    settings.selected_tts_model = Some("piper-en-us-amy-low".to_string());
    settings.tts_model_unload_timeout = Some(90);

    let state = build_tts_settings_state(&settings);

    assert!(state.tts_enabled);
    assert_eq!(
        state.selected_model_id.as_deref(),
        Some("piper-en-us-amy-low")
    );
    assert_eq!(state.model_unload_timeout_seconds, Some(90));
}

#[test]
fn update_tts_settings_applies_optional_fields() {
    let mut settings = get_default_settings();
    settings.tts_enabled = false;
    settings.tts_model_unload_timeout = Some(30);

    apply_tts_settings_update(&mut settings, Some(true), Some(120));

    assert!(settings.tts_enabled);
    assert_eq!(settings.tts_model_unload_timeout, Some(120));
}
