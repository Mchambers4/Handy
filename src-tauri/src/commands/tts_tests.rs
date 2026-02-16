use super::tts::{
    apply_tts_settings_update, build_tts_settings_state, map_tts_models_for_response,
    set_selected_tts_model,
};
use crate::managers::tts::TtsModelInfo;
use crate::settings::get_default_settings;

#[test]
fn list_tts_models_response_preserves_available_models() {
    let models = vec![TtsModelInfo {
        id: "piper-en-us-amy-low".to_string(),
        display_name: "Piper English (US) Amy".to_string(),
        language: "en-US".to_string(),
        installed: true,
        downloading: false,
        partial_size: 0,
        download_url: Some("https://example.com/model.onnx".to_string()),
    }];

    let response = map_tts_models_for_response(models.clone());

    assert_eq!(response.len(), 1);
    assert_eq!(response[0].id, models[0].id);
    assert_eq!(response[0].display_name, models[0].display_name);
}

#[test]
fn select_tts_model_updates_selected_model_in_settings() {
    let mut settings = get_default_settings();

    set_selected_tts_model(&mut settings, "piper-en-us-amy-low".to_string());

    assert_eq!(
        settings.selected_tts_model,
        Some("piper-en-us-amy-low".to_string())
    );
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
