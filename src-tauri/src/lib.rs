mod actions;
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
mod apple_intelligence;
mod audio_feedback;
pub mod audio_toolkit;
mod clipboard;
mod commands;
mod helpers;
mod input;
mod llm_client;
mod llm_inference;
mod local_llm;
mod managers;
mod needs_attention_notifier;
mod overlay;
mod settings;
mod shortcut;
mod signal_handle;
mod tray;
mod tray_i18n;
mod utils;
#[cfg(debug_assertions)]
use specta_typescript::{BigIntExportBehavior, Typescript};
use tauri_specta::{collect_commands, Builder};

use env_filter::Builder as EnvFilterBuilder;
use managers::audio::AudioRecordingManager;
use managers::debug_logs::{
    DebugLogSeverity, DebugLogsManager, TelemetryEventInput, TelemetryOutcome, TelemetryStage,
};
use managers::history::HistoryManager;
use managers::llm_models::LlmModelManager;
use managers::model::ModelManager;
use managers::model_boot::ModelBootManager;
use managers::model_bundle::ModelBundleManager;
use managers::notes::NotesManager;
use managers::qa::{ActiveThreadState, QAManager, QaAnswerState};
use managers::transcription::TranscriptionManager;
use managers::tts::TtsManager;
#[cfg(unix)]
use signal_hook::consts::SIGUSR2;
#[cfg(unix)]
use signal_hook::iterator::Signals;
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;
use tauri::image::Image;

use tauri::tray::TrayIconBuilder;
use tauri::Emitter;
use tauri::{AppHandle, Manager};
use tauri_plugin_autostart::{MacosLauncher, ManagerExt};
use tauri_plugin_log::{Builder as LogBuilder, RotationStrategy, Target, TargetKind};

use crate::settings::{get_settings, INTERNAL_POST_PROCESS_PROVIDER_ID};

// Global atomic to store the file log level filter
// We use u8 to store the log::LevelFilter as a number
pub static FILE_LOG_LEVEL: AtomicU8 = AtomicU8::new(log::LevelFilter::Debug as u8);

fn level_filter_from_u8(value: u8) -> log::LevelFilter {
    match value {
        0 => log::LevelFilter::Off,
        1 => log::LevelFilter::Error,
        2 => log::LevelFilter::Warn,
        3 => log::LevelFilter::Info,
        4 => log::LevelFilter::Debug,
        5 => log::LevelFilter::Trace,
        _ => log::LevelFilter::Trace,
    }
}

fn build_console_filter() -> env_filter::Filter {
    let mut builder = EnvFilterBuilder::new();

    match std::env::var("RUST_LOG") {
        Ok(spec) if !spec.trim().is_empty() => {
            if let Err(err) = builder.try_parse(&spec) {
                log::warn!(
                    "Ignoring invalid RUST_LOG value '{}': {}. Falling back to info-level console logging",
                    spec,
                    err
                );
                builder.filter_level(log::LevelFilter::Info);
            }
        }
        _ => {
            builder.filter_level(log::LevelFilter::Info);
        }
    }

    builder.build()
}

fn log_updater_config_diagnostics() {
    let config_raw = include_str!("../tauri.conf.json");
    let parsed = serde_json::from_str::<serde_json::Value>(config_raw);

    let Ok(config) = parsed else {
        log::warn!("Unable to parse tauri.conf.json for updater diagnostics");
        return;
    };

    let updater = &config["plugins"]["updater"];
    let pubkey = updater["pubkey"].as_str().unwrap_or_default();
    let endpoints = updater["endpoints"]
        .as_array()
        .map(|values| {
            values
                .iter()
                .filter_map(|value| value.as_str())
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();

    let has_placeholder_pubkey = pubkey.contains("__FORK_UPDATER_PUBKEY__");
    let has_placeholder_endpoint = endpoints
        .iter()
        .any(|value| value.contains("__FORK_UPDATER_ENDPOINTS__"));

    if has_placeholder_pubkey || has_placeholder_endpoint {
        log::warn!(
            "Updater configuration still contains placeholder values. Ensure CI injection ran before release packaging"
        );
    }

    log::info!(
        "Updater diagnostics: endpoint_count={}, pubkey_configured={}",
        endpoints.len(),
        !pubkey.trim().is_empty()
    );
}

#[derive(Default)]
struct ShortcutToggleStates {
    // Map: shortcut_binding_id -> is_active
    active_toggles: HashMap<String, bool>,
}

type ManagedToggleState = Mutex<ShortcutToggleStates>;

#[derive(Default)]
pub(crate) struct ShortcutPressTimingStates {
    // Map: shortcut_binding_id -> press start time
    pub pressed_at: HashMap<String, Instant>,
    // Bindings whose delayed hold start has already been triggered.
    pub hold_started: HashSet<String>,
    // Last quick-tap activation instant by binding id to prevent duplicate bursts.
    pub last_quick_activation_at: HashMap<String, Instant>,
}

pub(crate) type ManagedShortcutPressState = Mutex<ShortcutPressTimingStates>;

pub(crate) const QUICK_HOTKEY_INTERVIEW_ACTIVATE_EVENT: &str = "quick-hotkey-interview-activate";
pub(crate) const QUICK_HOTKEY_INTERVIEW_DEACTIVATE_EVENT: &str =
    "quick-hotkey-interview-deactivate";

pub(crate) fn emit_quick_hotkey_interview_activate(
    app: &AppHandle,
    payload: crate::commands::qa::QuickHotkeyInterviewActivationPayload,
) -> Result<(), String> {
    app.emit(QUICK_HOTKEY_INTERVIEW_ACTIVATE_EVENT, payload)
        .map_err(|e| e.to_string())
}

pub(crate) fn emit_quick_hotkey_interview_deactivate(app: &AppHandle) -> Result<(), String> {
    app.emit(QUICK_HOTKEY_INTERVIEW_DEACTIVATE_EVENT, ())
        .map_err(|e| e.to_string())
}

pub(crate) fn focus_main_window(app: &AppHandle) {
    if let Some(main_window) = app.get_webview_window("main") {
        // First, ensure the window is visible
        if let Err(e) = main_window.show() {
            log::error!("Failed to show window: {}", e);
        }
        // Then, bring it to the front and give it focus
        if let Err(e) = main_window.set_focus() {
            log::error!("Failed to focus window: {}", e);
        }
        // Optional: On macOS, ensure the app becomes active if it was an accessory
        #[cfg(target_os = "macos")]
        {
            if let Err(e) = app.set_activation_policy(tauri::ActivationPolicy::Regular) {
                log::error!("Failed to set activation policy to Regular: {}", e);
            }
        }
    } else {
        log::error!("Main window not found.");
    }
}

fn show_main_window(app: &AppHandle) {
    focus_main_window(app);
}

fn initialize_core_logic(app_handle: &AppHandle) {
    // Note: Enigo (keyboard/mouse simulation) is NOT initialized here.
    // The frontend is responsible for calling the `initialize_enigo` command
    // after onboarding completes. This avoids triggering permission dialogs
    // on macOS before the user is ready.

    // Initialize the managers
    let recording_manager = Arc::new(
        AudioRecordingManager::new(app_handle).expect("Failed to initialize recording manager"),
    );
    let model_manager =
        Arc::new(ModelManager::new(app_handle).expect("Failed to initialize model manager"));
    let model_bundle_manager = Arc::new(ModelBundleManager::new(app_handle));
    let llm_model_manager =
        Arc::new(LlmModelManager::new(app_handle).expect("Failed to initialize LLM model manager"));
    let transcription_manager = Arc::new(
        TranscriptionManager::new(app_handle, model_manager.clone())
            .expect("Failed to initialize transcription manager"),
    );
    let history_manager =
        Arc::new(HistoryManager::new(app_handle).expect("Failed to initialize history manager"));
    let _ = history_manager.get_first_needs_attention_entry();
    let debug_logs_manager = Arc::new(DebugLogsManager::new(app_handle));
    let notes_manager =
        Arc::new(NotesManager::new(app_handle).expect("Failed to initialize notes manager"));
    let qa_manager = Arc::new(QAManager::new(app_handle).expect("Failed to initialize QA manager"));
    let tts_manager =
        Arc::new(TtsManager::new(app_handle).expect("Failed to initialize TTS manager"));
    let model_boot_manager = Arc::new(
        ModelBootManager::new(
            app_handle,
            model_manager.clone(),
            model_bundle_manager.clone(),
            llm_model_manager.clone(),
            tts_manager.clone(),
        )
        .expect("Failed to initialize model boot manager"),
    );
    let qa_answer_state = QaAnswerState::new();
    let active_thread_state = ActiveThreadState::new();

    // Add managers to Tauri's managed state
    app_handle.manage(recording_manager.clone());
    app_handle.manage(model_manager.clone());
    app_handle.manage(model_bundle_manager.clone());
    app_handle.manage(llm_model_manager.clone());
    app_handle.manage(transcription_manager.clone());
    app_handle.manage(history_manager.clone());
    app_handle.manage(debug_logs_manager.clone());
    app_handle.manage(notes_manager.clone());
    app_handle.manage(qa_manager.clone());
    app_handle.manage(tts_manager.clone());
    app_handle.manage(model_boot_manager.clone());
    app_handle.manage(qa_answer_state);
    app_handle.manage(active_thread_state);

    let _ = debug_logs_manager.push_telemetry_event(TelemetryEventInput {
        level: DebugLogSeverity::Info,
        event: "system.bootstrap".to_string(),
        stage: TelemetryStage::System,
        outcome: TelemetryOutcome::Success,
        tag: "architectural.manager".to_string(),
        message: "Core managers initialized".to_string(),
        source: Some("lib.initialize_core_logic".to_string()),
        context: None,
        session_id: None,
        entity_ids: None,
        duration_ms: None,
        error: None,
        safe_context: None,
    });

    {
        let app_handle_clone = app_handle.clone();
        tauri::async_runtime::spawn(async move {
            tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;

            let settings = get_settings(&app_handle_clone);
            if settings.post_process_provider_id != INTERNAL_POST_PROCESS_PROVIDER_ID {
                log::info!(
                    "Local llama-server prewarm skipped: AI Processing Location is not local"
                );
                return;
            }

            match crate::local_llm::prewarm_llama_server(&app_handle_clone).await {
                Ok(()) => {
                    log::info!("Local llama-server prewarm complete");
                    if let Some(debug_logs_manager) =
                        app_handle_clone.try_state::<Arc<DebugLogsManager>>()
                    {
                        let _ = debug_logs_manager.push_telemetry_event(TelemetryEventInput {
                            level: DebugLogSeverity::Info,
                            event: "system.prewarm".to_string(),
                            stage: TelemetryStage::System,
                            outcome: TelemetryOutcome::Success,
                            tag: "operational.sync".to_string(),
                            message: "Local llama-server prewarm complete".to_string(),
                            source: Some("lib.prewarm".to_string()),
                            context: None,
                            session_id: None,
                            entity_ids: None,
                            duration_ms: None,
                            error: None,
                            safe_context: None,
                        });
                    }
                }
                Err(err) => {
                    if err.contains("No downloaded local LLM model available for prewarm") {
                        log::info!("Local llama-server prewarm skipped: {}", err);
                    } else {
                        log::warn!("Local llama-server prewarm skipped: {}", err);
                    }
                    if let Some(debug_logs_manager) =
                        app_handle_clone.try_state::<Arc<DebugLogsManager>>()
                    {
                        let _ = debug_logs_manager.push_telemetry_event(TelemetryEventInput {
                            level: DebugLogSeverity::Warn,
                            event: "system.prewarm".to_string(),
                            stage: TelemetryStage::System,
                            outcome: TelemetryOutcome::Error,
                            tag: "operational.sync".to_string(),
                            message: "Local llama-server prewarm skipped".to_string(),
                            source: Some("lib.prewarm".to_string()),
                            context: None,
                            session_id: None,
                            entity_ids: None,
                            duration_ms: None,
                            error: None,
                            safe_context: None,
                        });
                    }
                }
            }
        });
    }

    // Schedule periodic sync for history entries and notes
    {
        let history_manager_clone = history_manager.clone();
        let notes_manager_clone = notes_manager.clone();
        let app_handle_clone = app_handle.clone();

        // Trigger initial sync on startup
        tauri::async_runtime::spawn(async move {
            // Wait a bit for app to fully initialize
            tokio::time::sleep(tokio::time::Duration::from_secs(5)).await;

            if let Err(e) = history_manager_clone.trigger_sync().await {
                log::error!("Initial history sync failed: {}", e);
                if let Some(debug_logs_manager) =
                    app_handle_clone.try_state::<Arc<DebugLogsManager>>()
                {
                    let _ = debug_logs_manager.push_telemetry_event(TelemetryEventInput {
                        level: DebugLogSeverity::Warn,
                        event: "sync.history".to_string(),
                        stage: TelemetryStage::Sync,
                        outcome: TelemetryOutcome::Error,
                        tag: "operational.sync".to_string(),
                        message: "Initial history sync failed".to_string(),
                        source: Some("lib.periodic_sync".to_string()),
                        context: None,
                        session_id: None,
                        entity_ids: None,
                        duration_ms: None,
                        error: None,
                        safe_context: None,
                    });
                }
            }
            if let Err(e) = notes_manager_clone.trigger_sync().await {
                log::error!("Initial notes sync failed: {}", e);
                if let Some(debug_logs_manager) =
                    app_handle_clone.try_state::<Arc<DebugLogsManager>>()
                {
                    let _ = debug_logs_manager.push_telemetry_event(TelemetryEventInput {
                        level: DebugLogSeverity::Warn,
                        event: "sync.notes".to_string(),
                        stage: TelemetryStage::Sync,
                        outcome: TelemetryOutcome::Error,
                        tag: "operational.sync".to_string(),
                        message: "Initial notes sync failed".to_string(),
                        source: Some("lib.periodic_sync".to_string()),
                        context: None,
                        session_id: None,
                        entity_ids: None,
                        duration_ms: None,
                        error: None,
                        safe_context: None,
                    });
                }
            }

            // Set up periodic sync every 5 minutes
            let mut interval = tokio::time::interval(tokio::time::Duration::from_secs(300));
            interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);

            loop {
                interval.tick().await;

                // Check if sync is enabled before triggering
                if crate::settings::get_sync_enabled(&app_handle_clone) {
                    if let Err(e) = history_manager_clone.trigger_sync().await {
                        log::error!("Periodic history sync failed: {}", e);
                    }
                    if let Err(e) = notes_manager_clone.trigger_sync().await {
                        log::error!("Periodic notes sync failed: {}", e);
                    }
                }
            }
        });
    }

    // Periodically evaluate needs-attention notifications with persisted exponential backoff.
    {
        let app_handle_clone = app_handle.clone();
        tauri::async_runtime::spawn(async move {
            let mut interval = tokio::time::interval(tokio::time::Duration::from_secs(15));
            interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);

            loop {
                interval.tick().await;
                tray::tick_needs_attention_notifier(&app_handle_clone);
            }
        });
    }

    // Note: Shortcuts are NOT initialized here.
    // The frontend is responsible for calling the `initialize_shortcuts` command
    // after permissions are confirmed (on macOS) or after onboarding completes.
    // This matches the pattern used for Enigo initialization.

    #[cfg(unix)]
    let signals = Signals::new(&[SIGUSR2]).unwrap();
    // Set up SIGUSR2 signal handler for toggling transcription
    #[cfg(unix)]
    signal_handle::setup_signal_handler(app_handle.clone(), signals);

    // Apply macOS Accessory policy if starting hidden
    #[cfg(target_os = "macos")]
    {
        let settings = settings::get_settings(app_handle);
        if settings.start_hidden {
            let _ = app_handle.set_activation_policy(tauri::ActivationPolicy::Accessory);
        }
    }
    // Get the current theme to set the appropriate initial icon
    let initial_theme = tray::get_current_theme(app_handle);

    // Choose the appropriate initial icon based on theme
    let initial_state = tray::resolve_idle_like_tray_state(app_handle);
    let initial_icon_path = tray::get_icon_path(initial_theme, initial_state.clone());

    let tray = TrayIconBuilder::new()
        .icon(
            Image::from_path(
                app_handle
                    .path()
                    .resolve(initial_icon_path, tauri::path::BaseDirectory::Resource)
                    .unwrap(),
            )
            .unwrap(),
        )
        .show_menu_on_left_click(true)
        .icon_as_template(true)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "open_notes" => {
                show_main_window(app);
                if let Err(e) = app.emit("tray-open-recording-history", ()) {
                    log::error!("Failed to emit tray-open-recording-history event: {}", e);
                }
            }
            "cancel" => {
                use crate::utils::cancel_current_operation;

                // Use centralized cancellation that handles all operations
                cancel_current_operation(app);
            }
            "quit" => {
                app.exit(0);
            }
            _ => {}
        })
        .build(app_handle)
        .unwrap();
    app_handle.manage(tray);

    // Initialize tray menu with resolved state (idle vs needs attention)
    utils::update_tray_menu(app_handle, &initial_state, None);

    // Get the autostart manager and configure based on user setting
    let autostart_manager = app_handle.autolaunch();
    let settings = settings::get_settings(&app_handle);

    if settings.autostart_enabled {
        // Enable autostart if user has opted in
        let _ = autostart_manager.enable();
    } else {
        // Disable autostart if user has opted out
        let _ = autostart_manager.disable();
    }

    // Create the recording overlay window (hidden by default)
    utils::create_recording_overlay(app_handle);
}

#[tauri::command]
#[specta::specta]
fn trigger_update_check(app: AppHandle) -> Result<(), String> {
    let settings = settings::get_settings(&app);
    if !settings.update_checks_enabled {
        return Ok(());
    }
    app.emit("check-for-updates", ())
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // Parse console logging directives from RUST_LOG, falling back to info-level logging
    // when the variable is unset
    let console_filter = build_console_filter();
    log_updater_config_diagnostics();

    let specta_builder = Builder::<tauri::Wry>::new().commands(collect_commands![
        shortcut::change_binding,
        shortcut::reset_binding,
        shortcut::change_ptt_setting,
        shortcut::change_audio_feedback_setting,
        shortcut::change_audio_feedback_volume_setting,
        shortcut::change_sound_theme_setting,
        shortcut::change_start_hidden_setting,
        shortcut::change_autostart_setting,
        shortcut::change_translate_to_english_setting,
        shortcut::change_selected_language_setting,
        shortcut::change_overlay_position_setting,
        shortcut::change_debug_mode_setting,
        shortcut::change_word_correction_threshold_setting,
        shortcut::change_paste_method_setting,
        shortcut::change_clipboard_handling_setting,
        shortcut::change_post_process_enabled_setting,
        shortcut::change_post_process_cleanup_enabled_setting,
        shortcut::change_post_process_qa_enabled_setting,
        shortcut::change_username_setting,
        shortcut::change_rank_setting,
        shortcut::change_agency_setting,
        shortcut::change_jurisdiction_setting,
        shortcut::change_experimental_enabled_setting,
        shortcut::change_post_process_base_url_setting,
        shortcut::change_post_process_api_key_setting,
        shortcut::change_post_process_model_setting,
        shortcut::set_post_process_provider,
        shortcut::fetch_post_process_models,
        shortcut::add_post_process_prompt,
        shortcut::update_post_process_prompt,
        shortcut::delete_post_process_prompt,
        shortcut::set_post_process_selected_prompt,
        shortcut::update_custom_words,
        shortcut::suspend_binding,
        shortcut::resume_binding,
        shortcut::change_mute_while_recording_setting,
        shortcut::change_append_trailing_space_setting,
        shortcut::change_app_language_setting,
        shortcut::change_update_checks_setting,
        shortcut::change_local_llm_hello_model_path_setting,
        shortcut::change_local_llm_hello_max_tokens_setting,
        shortcut::change_local_llm_hello_temperature_setting,
        shortcut::change_local_llm_hello_top_p_setting,
        shortcut::change_keyboard_implementation_setting,
        shortcut::get_keyboard_implementation,
        shortcut::handy_keys::start_handy_keys_recording,
        shortcut::handy_keys::stop_handy_keys_recording,
        trigger_update_check,
        commands::cancel_operation,
        commands::get_app_dir_path,
        commands::get_app_settings,
        commands::get_default_settings,
        commands::get_log_dir_path,
        commands::set_log_level,
        commands::open_recordings_folder,
        commands::open_log_dir,
        commands::open_app_data_dir,
        commands::fetch_server_default_settings,
        commands::check_apple_intelligence_available,
        commands::initialize_enigo,
        commands::initialize_shortcuts,
        commands::model_boot::model_boot_status,
        commands::model_boot::start_model_provisioning,
        commands::model_boot::get_model_provisioning_state,
        commands::model_boot::retry_failed_model_provisioning,
        commands::model_bundle::install_model_bundle,
        commands::local_llm::run_local_llm_hello,
        commands::local_llm::get_llama_server_status_command,
        commands::models::get_available_models,
        commands::models::get_model_info,
        commands::models::download_model,
        commands::models::delete_model,
        commands::models::cancel_download,
        commands::models::set_active_model,
        commands::models::get_current_model,
        commands::models::get_transcription_model_status,
        commands::models::is_model_loading,
        commands::models::has_any_models_available,
        commands::models::has_any_models_or_downloads,
        commands::models::get_recommended_first_model,
        commands::llm_models::get_available_llm_models,
        commands::llm_models::get_current_llm_model,
        commands::llm_models::set_active_llm_model,
        commands::llm_models::download_llm_model,
        commands::llm_models::delete_llm_model,
        commands::tts::list_tts_models,
        commands::tts::get_tts_settings,
        commands::tts::download_tts_model,
        commands::tts::select_tts_model,
        commands::tts::update_tts_settings,
        commands::tts::get_tts_provider_settings,
        commands::tts::set_tts_provider_api_key,
        commands::tts::update_tts_provider_settings,
        commands::audio::update_microphone_mode,
        commands::audio::get_microphone_mode,
        commands::audio::get_available_microphones,
        commands::audio::set_selected_microphone,
        commands::audio::get_selected_microphone,
        commands::audio::get_available_output_devices,
        commands::audio::set_selected_output_device,
        commands::audio::get_selected_output_device,
        commands::audio::play_test_sound,
        commands::audio::check_custom_sounds,
        commands::audio::set_clamshell_microphone,
        commands::audio::get_clamshell_microphone,
        commands::audio::is_recording,
        commands::transcription::set_model_unload_timeout,
        commands::transcription::get_model_load_status,
        commands::transcription::unload_model_manually,
        commands::history::get_history_entries,
        commands::history::list_archived_history_entries,
        commands::history::toggle_history_entry_saved,
        commands::history::get_audio_file_path,
        commands::history::archive_history_entry,
        commands::history::unarchive_history_entry,
        commands::history::update_history_limit,
        commands::history::update_recording_retention_period,
        commands::history::trigger_sync_now,
        commands::debug_logs::get_debug_logs_snapshot,
        commands::debug_logs::get_debug_log_taxonomy,
        commands::debug_logs::subscribe_debug_logs,
        commands::debug_logs::telemetry_get_events,
        commands::debug_logs::telemetry_clear_events,
        commands::debug_logs::telemetry_export_session,
        commands::qa::list_qa_threads,
        commands::qa::get_qa_thread,
        commands::qa::start_qa_answer_recording,
        commands::qa::arm_qa_answer_thread,
        commands::qa::clear_qa_answer_thread,
        commands::qa::set_active_thread,
        commands::qa::clear_active_thread,
        commands::qa::regenerate_qa_questions,
        commands::qa::regenerate_qa_narrative,
        commands::qa::rerun_qa_thread,
        commands::notes::list_notes,
        commands::notes::create_note,
        commands::notes::get_note,
        commands::notes::update_note,
        commands::notes::delete_note,
        commands::notes::retry_note_sync,
        helpers::clamshell::is_laptop,
    ]);

    #[cfg(debug_assertions)]
    {
        let export_bindings = std::env::var("HANDY_EXPORT_BINDINGS").is_ok();
        let export_only = std::env::var("HANDY_EXPORT_BINDINGS_ONLY").is_ok();

        if export_bindings {
            if let Err(err) = specta_builder.export(
                Typescript::default().bigint(BigIntExportBehavior::Number),
                "../src/bindings.ts",
            ) {
                log::warn!("Skipping TypeScript bindings export: {err}");
            }

            if export_only {
                log::info!("HANDY_EXPORT_BINDINGS_ONLY set; exiting after bindings export");
                return;
            }
        }
    }

    let builder = tauri::Builder::default().plugin(
        LogBuilder::new()
            .level(log::LevelFilter::Trace) // Set to most verbose level globally
            .max_file_size(500_000)
            .rotation_strategy(RotationStrategy::KeepOne)
            .clear_targets()
            .targets([
                // Console output respects RUST_LOG environment variable
                Target::new(TargetKind::Stdout).filter({
                    let console_filter = console_filter.clone();
                    move |metadata| console_filter.enabled(metadata)
                }),
                // File logs respect the user's settings (stored in FILE_LOG_LEVEL atomic)
                Target::new(TargetKind::LogDir {
                    file_name: Some("handy".into()),
                })
                .filter(|metadata| {
                    let file_level = FILE_LOG_LEVEL.load(Ordering::Relaxed);
                    metadata.level() <= level_filter_from_u8(file_level)
                }),
            ])
            .build(),
    );

    #[cfg(target_os = "macos")]
    let builder = builder.plugin(tauri_nspanel::init());

    builder
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            show_main_window(app);
        }))
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_os::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_macos_permissions::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_store::Builder::default().build())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            Some(vec![]),
        ))
        .manage(Mutex::new(ShortcutToggleStates::default()))
        .manage(Mutex::new(ShortcutPressTimingStates::default()))
        .setup(move |app| {
            let settings = get_settings(&app.handle());
            let tauri_log_level: tauri_plugin_log::LogLevel = settings.log_level.into();
            let file_log_level: log::Level = tauri_log_level.into();
            // Store the file log level in the atomic for the filter to use
            FILE_LOG_LEVEL.store(file_log_level.to_level_filter() as u8, Ordering::Relaxed);
            let app_handle = app.handle().clone();

            initialize_core_logic(&app_handle);

            // Show main window only if not starting hidden
            if !settings.start_hidden {
                if let Some(main_window) = app_handle.get_webview_window("main") {
                    main_window.show().unwrap();
                    main_window.set_focus().unwrap();
                }
            }

            Ok(())
        })
        .on_window_event(|window, event| match event {
            tauri::WindowEvent::CloseRequested { api, .. } => {
                api.prevent_close();
                let _res = window.hide();
                #[cfg(target_os = "macos")]
                {
                    let res = window
                        .app_handle()
                        .set_activation_policy(tauri::ActivationPolicy::Accessory);
                    if let Err(e) = res {
                        log::error!("Failed to set activation policy: {}", e);
                    }
                }
            }
            tauri::WindowEvent::ThemeChanged(theme) => {
                log::info!("Theme changed to: {:?}", theme);
                // Update tray icon to match new theme while preserving idle/needs-attention state
                utils::set_idle_like_tray_icon(&window.app_handle());
            }
            _ => {}
        })
        .invoke_handler(specta_builder.invoke_handler())
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(|_app_handle, event| match event {
            tauri::RunEvent::ExitRequested { .. } | tauri::RunEvent::Exit => {
                if let Err(err) = tauri::async_runtime::block_on(
                    crate::local_llm::shutdown_llama_server_on_exit(),
                ) {
                    log::warn!("llama-server shutdown hook failed: {}", err);
                }
            }
            _ => {}
        });
}
