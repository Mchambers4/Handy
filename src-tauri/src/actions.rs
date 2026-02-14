#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
use crate::apple_intelligence;
use crate::audio_feedback::{
    play_feedback_sound, play_feedback_sound_blocking, play_notification_ding, SoundType,
};
use crate::local_llm::{
    parse_questions_batch, render_qa_block, render_prompt_template, run_cleanup_prompt_server,
    run_final_prompt_server, run_question_prompt_server, LocalLlmHelloSettings, LlmQuestionsBatch,
};
use crate::managers::audio::AudioRecordingManager;
use crate::managers::history::HistoryManager;
use crate::managers::qa::{
    ActiveThreadState, QAManager, QaAnswerState, QaSessionAudioMode, QaThreadStatus,
};
use crate::managers::tts::TtsManager;
use crate::managers::transcription::TranscriptionManager;
use crate::settings::{
    get_settings, resolve_post_process_prompt, AppSettings, APPLE_INTELLIGENCE_PROVIDER_ID,
    INTERNAL_POST_PROCESS_PROVIDER_ID,
};
use crate::shortcut;
use crate::tray::{change_tray_icon, set_idle_like_tray_icon, TrayIconState};
use crate::utils::{self, show_recording_overlay, show_transcribing_overlay};
use crate::ManagedToggleState;
use chrono::Utc;
use ferrous_opencc::{config::BuiltinConfig, OpenCC};
use log::{debug, error};
use once_cell::sync::Lazy;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Instant;
use tauri::AppHandle;
use tauri::Manager;

// Shortcut Action Trait
pub trait ShortcutAction: Send + Sync {
    fn start(&self, app: &AppHandle, binding_id: &str, shortcut_str: &str);
    fn stop(&self, app: &AppHandle, binding_id: &str, shortcut_str: &str);
}

// Transcribe Action
struct TranscribeAction;


fn build_local_llm_settings(settings: &AppSettings) -> LocalLlmHelloSettings {
    LocalLlmHelloSettings {
        model_path: settings.local_llm_hello_model_path.clone(),
        max_tokens: settings.local_llm_hello_max_tokens,
        temperature: settings.local_llm_hello_temperature,
        top_p: settings.local_llm_hello_top_p,
        stop_on_newline: false,
        grammar: None,
        grammar_root: None,
    }
}

fn resolve_external_model(settings: &AppSettings, provider_id: &str) -> Result<String, String> {
    let model = settings
        .post_process_models
        .get(provider_id)
        .cloned()
        .unwrap_or_default();
    if model.trim().is_empty() {
        return Err(format!(
            "Post-processing provider '{}' has no model configured",
            provider_id
        ));
    }
    Ok(model)
}

pub(crate) fn mark_thread_audio_mode_hotkey(app: &AppHandle, thread_id: &str) {
    let qa_state = app.state::<QaAnswerState>();
    qa_state.set_audio_mode(thread_id, QaSessionAudioMode::HotkeyEnabled);
}

pub(crate) fn ensure_thread_audio_mode_initialized(app: &AppHandle, thread_id: &str) {
    let qa_state = app.state::<QaAnswerState>();
    qa_state.initialize_audio_mode(thread_id, QaSessionAudioMode::UiDisabled);
}

pub(crate) fn maybe_speak_current_question_for_thread(app: &AppHandle, thread_id: &str) {
    let qa_state = app.state::<QaAnswerState>();
    let qa_manager = app.state::<Arc<QAManager>>();
    let thread_detail = match qa_manager.get_thread_detail(thread_id) {
        Ok(Some(detail)) => detail,
        Ok(None) => return,
        Err(err) => {
            debug!(
                "Failed to load QA thread for TTS playback: thread_id={} error={}",
                thread_id, err
            );
            return;
        }
    };

    if !qa_state.should_autoplay_current_question(
        thread_id,
        thread_detail.current_question.as_deref(),
    ) {
        return;
    }

    let question = thread_detail.current_question.unwrap_or_default();

    let tts_manager = app.state::<Arc<TtsManager>>().inner().clone();
    let thread_id_owned = thread_id.to_string();
    let question_owned = question.clone();
    std::thread::spawn(move || {
        if let Err(err) = tts_manager.speak_cached_or_fetch_question(&thread_id_owned, &question_owned)
        {
            debug!("Current-question TTS playback skipped/failed: {}", err);
        }
    });
}

pub(crate) fn maybe_speak_next_question_for_thread(
    app: &AppHandle,
    thread_id: &str,
    next_question: Option<&str>,
) {
    let qa_state = app.state::<QaAnswerState>();
    if !qa_state.should_autoplay_next_question(thread_id, next_question) {
        return;
    }

    let question = next_question.unwrap_or_default().to_string();
    let tts_manager = app.state::<Arc<TtsManager>>().inner().clone();
    let thread_id_owned = thread_id.to_string();
    std::thread::spawn(move || {
        if let Err(err) = tts_manager.speak_cached_or_fetch_question(&thread_id_owned, &question) {
            debug!("Next-question TTS playback skipped/failed: {}", err);
        }
    });
}

async fn run_cleanup_step(
    app: &AppHandle,
    settings: &AppSettings,
    thread_id: &str,
    transcript: &str,
) -> Result<String, String> {
    let prompt = resolve_post_process_prompt(settings, "cleanup", "Cleanup")?;
    let provider = settings
        .active_post_process_provider()
        .cloned()
        .ok_or_else(|| "Post-processing enabled but no provider is selected".to_string())?;

    if provider.id == INTERNAL_POST_PROCESS_PROVIDER_ID {
        if !provider.available {
            return Err(provider
                .reason_unavailable
                .clone()
                .unwrap_or_else(|| "Internal provider is unavailable".to_string()));
        }
        return run_cleanup_prompt_server(
            app,
            &build_local_llm_settings(settings),
            thread_id,
            &prompt,
            transcript,
            &settings.username,
            &settings.rank,
        )
        .await
        .map_err(|err| err.message);
    }

    let processed_prompt = render_prompt_template(
        &prompt,
        transcript,
        transcript,
        "",
        &settings.username,
        &settings.rank,
    );
    let model = resolve_external_model(settings, &provider.id)?;

    if provider.id == APPLE_INTELLIGENCE_PROVIDER_ID {
        #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
        {
            if !apple_intelligence::check_apple_intelligence_availability() {
                return Err("Apple Intelligence is not available on this device".to_string());
            }
            let token_limit = model.trim().parse::<i32>().unwrap_or(0);
            return apple_intelligence::process_text(&processed_prompt, token_limit)
                .map_err(|err| err.to_string())
                .and_then(|result| {
                    if result.trim().is_empty() {
                        Err("Apple Intelligence returned an empty response".to_string())
                    } else {
                        Ok(result)
                    }
                });
        }

        #[cfg(not(all(target_os = "macos", target_arch = "aarch64")))]
        {
            return Err("Apple Intelligence is only available on Apple silicon Macs".to_string());
        }
    }

    let api_key = settings
        .post_process_api_keys
        .get(&provider.id)
        .cloned()
        .unwrap_or_default();
    crate::llm_client::send_chat_completion_text(&provider, api_key, &model, processed_prompt)
        .await
}

pub(crate) async fn run_question_step(
    app: &AppHandle,
    settings: &AppSettings,
    thread_id: &str,
    transcript: &str,
    qa_entries: &[crate::managers::qa::QaEntry],
) -> Result<LlmQuestionsBatch, String> {

    let prompt_template = resolve_post_process_prompt(settings, "qa", "Q&A")?;
    let qa_block = render_qa_block(qa_entries);
    let prompt = render_prompt_template(
        &prompt_template,
        transcript,
        transcript,
        &qa_block,
        &settings.username,
        &settings.rank,
    );
    let provider = settings
        .active_post_process_provider()
        .cloned()
        .ok_or_else(|| "Post-processing enabled but no provider is selected".to_string())?;

    if provider.id == INTERNAL_POST_PROCESS_PROVIDER_ID {
        if !provider.available {
            return Err(provider
                .reason_unavailable
                .clone()
                .unwrap_or_else(|| "Internal provider is unavailable".to_string()));
        }
        return run_question_prompt_server(
            app,
            &build_local_llm_settings(settings),
            thread_id,
            &prompt_template,
            transcript,
            qa_entries,
            &settings.username,
            &settings.rank,
        )
        .await
        .map_err(|err| err.message);
    }

    let model = resolve_external_model(settings, &provider.id)?;

    let raw = if provider.id == APPLE_INTELLIGENCE_PROVIDER_ID {
        #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
        {
            if !apple_intelligence::check_apple_intelligence_availability() {
                return Err("Apple Intelligence is not available on this device".to_string());
            }
            let token_limit = model.trim().parse::<i32>().unwrap_or(0);
            apple_intelligence::process_text(&prompt, token_limit)
                .map_err(|err| err.to_string())?
        }

        #[cfg(not(all(target_os = "macos", target_arch = "aarch64")))]
        {
            return Err("Apple Intelligence is only available on Apple silicon Macs".to_string());
        }
    } else {
        let api_key = settings
            .post_process_api_keys
            .get(&provider.id)
            .cloned()
            .unwrap_or_default();
        crate::llm_client::send_chat_completion_text(&provider, api_key, &model, prompt).await?
    };

    log::info!(
        "QA question-step raw response: thread_id={} provider={} model={} payload={}",
        thread_id,
        provider.id,
        model,
        raw
    );

    Ok(parse_questions_batch(&raw))
}

pub(crate) async fn run_report_step(
    app: &AppHandle,
    settings: &AppSettings,
    thread_id: &str,
    transcript: &str,
    cleaned_transcript: &str,
    qa_entries: &[crate::managers::qa::QaEntry],
) -> Result<String, String> {
    let prompt_template = resolve_post_process_prompt(settings, "report", "Report")?;
    let qa_block = render_qa_block(qa_entries);
    let prompt = render_prompt_template(
        &prompt_template,
        transcript,
        cleaned_transcript,
        &qa_block,
        &settings.username,
        &settings.rank,
    );
    let provider = settings
        .active_post_process_provider()
        .cloned()
        .ok_or_else(|| "Post-processing enabled but no provider is selected".to_string())?;

    if provider.id == INTERNAL_POST_PROCESS_PROVIDER_ID {
        if !provider.available {
            return Err(provider
                .reason_unavailable
                .clone()
                .unwrap_or_else(|| "Internal provider is unavailable".to_string()));
        }
        return run_final_prompt_server(
            app,
            &build_local_llm_settings(settings),
            thread_id,
            &prompt_template,
            transcript,
            cleaned_transcript,
            qa_entries,
            &settings.username,
            &settings.rank,
        )
        .await
        .map(|output| output.narrative)
        .map_err(|err| err.message);
    }

    let model = resolve_external_model(settings, &provider.id)?;

    if provider.id == APPLE_INTELLIGENCE_PROVIDER_ID {
        #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
        {
            if !apple_intelligence::check_apple_intelligence_availability() {
                return Err("Apple Intelligence is not available on this device".to_string());
            }
            let token_limit = model.trim().parse::<i32>().unwrap_or(0);
            let result = apple_intelligence::process_text(&prompt, token_limit)
                .map_err(|err| err.to_string())?;
            if result.trim().is_empty() {
                return Err("Apple Intelligence returned an empty response".to_string());
            }
            return Ok(result);
        }

        #[cfg(not(all(target_os = "macos", target_arch = "aarch64")))]
        {
            return Err("Apple Intelligence is only available on Apple silicon Macs".to_string());
        }
    }

    let api_key = settings
        .post_process_api_keys
        .get(&provider.id)
        .cloned()
        .unwrap_or_default();
    crate::llm_client::send_chat_completion_text(&provider, api_key, &model, prompt).await
}

async fn maybe_convert_chinese_variant(
    settings: &AppSettings,
    transcription: &str,
) -> Option<String> {
    // Check if language is set to Simplified or Traditional Chinese
    let is_simplified = settings.selected_language == "zh-Hans";
    let is_traditional = settings.selected_language == "zh-Hant";

    if !is_simplified && !is_traditional {
        debug!("selected_language is not Simplified or Traditional Chinese; skipping translation");
        return None;
    }

    debug!(
        "Starting Chinese translation using OpenCC for language: {}",
        settings.selected_language
    );

    // Use OpenCC to convert based on selected language
    let config = if is_simplified {
        // Convert Traditional Chinese to Simplified Chinese
        BuiltinConfig::Tw2sp
    } else {
        // Convert Simplified Chinese to Traditional Chinese
        BuiltinConfig::S2twp
    };

    match OpenCC::from_config(config) {
        Ok(converter) => {
            let converted = converter.convert(transcription);
            debug!(
                "OpenCC translation completed. Input length: {}, Output length: {}",
                transcription.len(),
                converted.len()
            );
            Some(converted)
        }
        Err(e) => {
            error!("Failed to initialize OpenCC converter: {}. Falling back to original transcription.", e);
            None
        }
    }
}

impl ShortcutAction for TranscribeAction {
    fn start(&self, app: &AppHandle, binding_id: &str, _shortcut_str: &str) {
        let start_time = Instant::now();
        debug!("TranscribeAction::start called for binding: {}", binding_id);

        // Load model in the background
        let tm = app.state::<Arc<TranscriptionManager>>();
        tm.initiate_model_load();

        let binding_id = binding_id.to_string();
        change_tray_icon(app, TrayIconState::Recording);
        show_recording_overlay(app);

        let rm = app.state::<Arc<AudioRecordingManager>>();

        // Get the microphone mode to determine audio feedback timing
        let settings = get_settings(app);
        let is_always_on = settings.always_on_microphone;
        debug!("Microphone mode - always_on: {}", is_always_on);

        let mut recording_started = false;
        if is_always_on {
            // Always-on mode: Play audio feedback immediately, then apply mute after sound finishes
            debug!("Always-on mode: Playing audio feedback immediately");
            let rm_clone = Arc::clone(&rm);
            let app_clone = app.clone();
            // The blocking helper exits immediately if audio feedback is disabled,
            // so we can always reuse this thread to ensure mute happens right after playback.
            std::thread::spawn(move || {
                play_feedback_sound_blocking(&app_clone, SoundType::Start);
                rm_clone.apply_mute();
            });

            recording_started = rm.try_start_recording(&binding_id);
            debug!("Recording started: {}", recording_started);
        } else {
            // On-demand mode: Start recording first, then play audio feedback, then apply mute
            // This allows the microphone to be activated before playing the sound
            debug!("On-demand mode: Starting recording first, then audio feedback");
            let recording_start_time = Instant::now();
            if rm.try_start_recording(&binding_id) {
                recording_started = true;
                debug!("Recording started in {:?}", recording_start_time.elapsed());
                // Small delay to ensure microphone stream is active
                let app_clone = app.clone();
                let rm_clone = Arc::clone(&rm);
                std::thread::spawn(move || {
                    std::thread::sleep(std::time::Duration::from_millis(100));
                    debug!("Handling delayed audio feedback/mute sequence");
                    // Helper handles disabled audio feedback by returning early, so we reuse it
                    // to keep mute sequencing consistent in every mode.
                    play_feedback_sound_blocking(&app_clone, SoundType::Start);
                    rm_clone.apply_mute();
                });
            } else {
                debug!("Failed to start recording");
            }
        }

        if recording_started {
            // Dynamically register the cancel shortcut in a separate task to avoid deadlock
            shortcut::register_cancel_shortcut(app);
        }

        debug!(
            "TranscribeAction::start completed in {:?}",
            start_time.elapsed()
        );
    }

    fn stop(&self, app: &AppHandle, binding_id: &str, _shortcut_str: &str) {
        // Unregister the cancel shortcut when transcription stops
        shortcut::unregister_cancel_shortcut(app);

        let stop_time = Instant::now();
        debug!("TranscribeAction::stop called for binding: {}", binding_id);

        let ah = app.clone();
        let rm = Arc::clone(&app.state::<Arc<AudioRecordingManager>>());
        let tm = Arc::clone(&app.state::<Arc<TranscriptionManager>>());
        let hm = Arc::clone(&app.state::<Arc<HistoryManager>>());
        let qa = Arc::clone(&app.state::<Arc<QAManager>>());

        change_tray_icon(app, TrayIconState::Transcribing);
        show_transcribing_overlay(app);

        // Unmute before playing audio feedback so the stop sound is audible
        rm.remove_mute();

        // Play audio feedback for recording stop
        play_feedback_sound(app, SoundType::Stop);

        let binding_id = binding_id.to_string(); // Clone binding_id for the async task

        tauri::async_runtime::spawn(async move {
            let binding_id = binding_id.clone(); // Clone for the inner async task
            debug!(
                "Starting async transcription task for binding: {}",
                binding_id
            );

            let stop_recording_time = Instant::now();
            if let Some(samples) = rm.stop_recording(&binding_id) {
                debug!(
                    "Recording stopped and samples retrieved in {:?}, sample count: {}",
                    stop_recording_time.elapsed(),
                    samples.len()
                );

                let transcription_time = Instant::now();
                let samples_clone = samples.clone(); // Clone for history saving
                match tm.transcribe(samples) {
                    Ok(transcription) => {
                        debug!(
                            "Transcription completed in {:?}: '{}'",
                            transcription_time.elapsed(),
                            transcription
                        );
                        if !transcription.is_empty() {
                            let settings = get_settings(&ah);
                            let mut final_text = transcription.clone();
                            let post_process_prompt: Option<String> = None;
                            let qa_thread_id = ah.state::<QaAnswerState>().get_active();
                            let active_thread_id = ah.state::<ActiveThreadState>().get_active();

                            // First, check if Chinese variant conversion is needed
                            if let Some(converted_text) =
                                maybe_convert_chinese_variant(&settings, &transcription).await
                            {
                                final_text = converted_text;
                            }

                            let post_processed_text = if final_text != transcription {
                                // Chinese conversion was applied but no LLM post-processing
                                Some(final_text.clone())
                            } else {
                                None
                            };

                            // Save to history with post-processed text and prompt
                            let hm_clone = Arc::clone(&hm);
                            let qa_clone = Arc::clone(&qa);
                            let ah_for_qa = ah.clone();
                            let final_text_for_qa = final_text.clone();
                            let qa_thread_id_for_spawn = qa_thread_id.clone();
                            let active_thread_id_for_spawn = active_thread_id.clone();
                            let transcription_for_history = transcription.clone();
                            tauri::async_runtime::spawn(async move {
                                if let Some(thread_id) = qa_thread_id_for_spawn {
                                    let thread_record = match qa_clone.get_thread_record(&thread_id)
                                    {
                                        Ok(record) => record,
                                        Err(e) => {
                                            error!(
                                                "Failed to fetch QA thread {}: {}",
                                                thread_id, e
                                            );
                                            return;
                                        }
                                    };

                                    let thread_record = match thread_record {
                                        Some(record) => record,
                                        None => {
                                            error!("QA thread not found for answer recording");
                                            return;
                                        }
                                    };

                                    let pending_question = match qa_clone
                                        .next_unanswered_question(&thread_id)
                                    {
                                        Ok(Some(question)) => question,
                                        Ok(None) => {
                                            ah_for_qa.state::<QaAnswerState>().clear_active();
                                            let _ = qa_clone.update_thread_question(
                                                &thread_id,
                                                QaThreadStatus::Error,
                                                thread_record.step_index,
                                                None,
                                                Some("Missing pending question".to_string()),
                                            );
                                            return;
                                        }
                                        Err(e) => {
                                            let _ = qa_clone.update_thread_question(
                                                &thread_id,
                                                QaThreadStatus::Error,
                                                thread_record.step_index,
                                                None,
                                                Some(e.to_string()),
                                            );
                                            return;
                                        }
                                    };

                                    let question = pending_question.question.clone();

                                    let raw_answer = final_text_for_qa.clone();

                                    let inserted = match qa_clone.insert_qa_entry(
                                        &thread_id,
                                        pending_question.order_index,
                                        Some(pending_question.id),
                                        &question,
                                        &raw_answer,
                                    ) {
                                        Ok(inserted) => inserted,
                                        Err(e) => {
                                            error!("Failed to insert QA entry: {}", e);
                                            let _ = qa_clone.update_thread_question(
                                                &thread_id,
                                                QaThreadStatus::Error,
                                                pending_question.order_index,
                                                None,
                                                Some(e.to_string()),
                                            );
                                            return;
                                        }
                                    };

                                    if inserted {
                                        let raw_block = QAManager::format_qa_append_block(
                                            &question,
                                            &raw_answer,
                                        );
                                        if let Err(e) = qa_clone.append_to_transcript(
                                            thread_record.transcript_id,
                                            &raw_block,
                                        ) {
                                            error!("Failed to append QA block: {}", e);
                                        }
                                    }

                                    if let Err(e) = qa_clone.mark_pending_question_answered(
                                        &thread_id,
                                        pending_question.id,
                                    ) {
                                        let _ = qa_clone.update_thread_question(
                                            &thread_id,
                                            QaThreadStatus::Error,
                                            pending_question.order_index,
                                            None,
                                            Some(e.to_string()),
                                        );
                                        return;
                                    }

                                    let tts_manager_for_cleanup =
                                        ah_for_qa.state::<Arc<TtsManager>>().inner().clone();
                                    tts_manager_for_cleanup
                                        .delete_question_audio_cache(&thread_id, &question);

                                    let transcript_text = match qa_clone
                                        .get_transcript_text(thread_record.transcript_id)
                                    {
                                        Ok(text) => text,
                                        Err(e) => {
                                            error!("Failed to load transcript text: {}", e);
                                            return;
                                        }
                                    };

                                    let next_pending = match qa_clone
                                        .next_unanswered_question(&thread_id)
                                    {
                                        Ok(next) => next,
                                        Err(err) => {
                                            let _ = qa_clone.update_thread_question(
                                                &thread_id,
                                                QaThreadStatus::Error,
                                                pending_question.order_index,
                                                None,
                                                Some(err.to_string()),
                                            );
                                            return;
                                        }
                                    };

                                    let ready_for_final = next_pending.is_none();
                                    let thread_status = if ready_for_final {
                                        QaThreadStatus::ReadyForFinal
                                    } else {
                                        QaThreadStatus::NeedsAnswer
                                    };

                                    if ready_for_final {
                                        ah_for_qa.state::<QaAnswerState>().clear_active();
                                    }

                                    let current_question = next_pending
                                        .as_ref()
                                        .map(|question| question.question.clone());

                                    if let Err(e) = qa_clone.update_thread_question(
                                        &thread_id,
                                        thread_status.clone(),
                                        next_pending
                                            .as_ref()
                                            .map(|question| question.order_index)
                                            .unwrap_or(pending_question.order_index),
                                        current_question.clone(),
                                        None,
                                    ) {
                                        error!("Failed to update QA thread question: {}", e);
                                    } else if thread_status == QaThreadStatus::NeedsAnswer {
                                        maybe_speak_next_question_for_thread(
                                            &ah_for_qa,
                                            &thread_id,
                                            current_question.as_deref(),
                                        );
                                        play_notification_ding(&ah_for_qa);
                                    }

                                    let settings = get_settings(&ah_for_qa);

                                    if ready_for_final {
                                        let qa_entries = match qa_clone
                                            .list_entries_for_thread(&thread_id)
                                        {
                                            Ok(entries) => entries,
                                            Err(e) => {
                                                let _ = qa_clone.update_thread_question(
                                                    &thread_id,
                                                    QaThreadStatus::Error,
                                                    pending_question.order_index,
                                                    None,
                                                    Some(e.to_string()),
                                                );
                                                return;
                                            }
                                        };

                                        let report_transcript = if settings.post_process_cleanup_enabled {
                                            match run_cleanup_step(
                                                &ah_for_qa,
                                                &settings,
                                                &thread_id,
                                                &transcript_text,
                                            )
                                            .await
                                            {
                                                Ok(cleaned) => cleaned,
                                                Err(err) => {
                                                    let _ = qa_clone.update_thread_question(
                                                        &thread_id,
                                                        QaThreadStatus::Error,
                                                        pending_question.order_index,
                                                        None,
                                                        Some(err),
                                                    );
                                                    return;
                                                }
                                            }
                                        } else {
                                            transcript_text.clone()
                                        };

                                        let final_result = run_report_step(
                                            &ah_for_qa,
                                            &settings,
                                            &thread_id,
                                            &transcript_text,
                                            &report_transcript,
                                            &qa_entries,
                                        )
                                        .await;

                                        match final_result {
                                            Ok(narrative) => {
                                                if let Err(e) = qa_clone.set_draft_narrative(
                                                    &thread_id,
                                                    narrative,
                                                ) {
                                                    error!(
                                                        "Failed to set draft narrative: {}",
                                                        e
                                                    );
                                                }
                                            }
                                            Err(err) => {
                                                let _ = qa_clone.update_thread_question(
                                                    &thread_id,
                                                    QaThreadStatus::Error,
                                                    pending_question.order_index,
                                                    None,
                                                    Some(err),
                                                );
                                            }
                                        }
                                    }

                                    set_idle_like_tray_icon(&ah_for_qa);

                                    return;
                                }

                                if let Some(thread_id) = active_thread_id_for_spawn {
                                    let thread_record = match qa_clone.get_thread_record(&thread_id)
                                    {
                                        Ok(record) => record,
                                        Err(e) => {
                                            error!(
                                                "Failed to fetch active thread {}: {}",
                                                thread_id, e
                                            );
                                            return;
                                        }
                                    };

                                    let thread_record = match thread_record {
                                        Some(record) => record,
                                        None => {
                                            error!("Active thread not found for continuation");
                                            return;
                                        }
                                    };

                                    let settings = get_settings(&ah_for_qa);
                                    let cleaned_text = if settings.post_process_cleanup_enabled {
                                        match run_cleanup_step(
                                            &ah_for_qa,
                                            &settings,
                                            &thread_id,
                                            &final_text_for_qa,
                                        )
                                        .await
                                        {
                                            Ok(cleaned) => cleaned,
                                            Err(err) => {
                                                error!("Failed to clean continuation text: {}", err);
                                                final_text_for_qa.clone()
                                            }
                                        }
                                    } else {
                                        final_text_for_qa.clone()
                                    };

                                    let timestamped_text = HistoryManager::format_transcript_text(
                                        Utc::now().timestamp(),
                                        &cleaned_text,
                                    );
                                    if let Err(e) = qa_clone.append_to_transcript(
                                        thread_record.transcript_id,
                                        &timestamped_text,
                                    ) {
                                        error!("Failed to append continuation text: {}", e);
                                    }

                                    if let Err(e) = hm_clone
                                        .replace_entry_audio(thread_record.transcript_id, samples_clone)
                                        .await
                                    {
                                        error!("Failed to replace continuation audio: {}", e);
                                    }

                                    return;
                                }

                                let entry_id = match hm_clone
                                    .save_transcription(
                                        samples_clone,
                                        transcription_for_history,
                                        post_processed_text,
                                        post_process_prompt,
                                    )
                                    .await
                                {
                                    Ok(entry_id) => entry_id,
                                    Err(e) => {
                                        error!("Failed to save transcription to history: {}", e);
                                        return;
                                    }
                                };

                                let thread_record =
                                    match qa_clone.get_thread_by_transcript(entry_id) {
                                        Ok(record) => record,
                                        Err(e) => {
                                            error!(
                                                "Failed to fetch QA thread for transcript {}: {}",
                                                entry_id, e
                                            );
                                            return;
                                        }
                                    };

                                let thread_id = match thread_record {
                                    Some(record)
                                        if record.status != QaThreadStatus::Captured
                                            && record.status != QaThreadStatus::Error =>
                                    {
                                        return;
                                    }
                                    Some(record) => record.thread_id,
                                    None => match qa_clone.create_or_get_thread(entry_id) {
                                        Ok(thread_id) => thread_id,
                                        Err(e) => {
                                            error!("Failed to create QA thread: {}", e);
                                            return;
                                        }
                                    },
                                };

                                let _ = qa_clone.update_thread_question(
                                    &thread_id,
                                    QaThreadStatus::Captured,
                                    0,
                                    None,
                                    None,
                                );

                                let settings = get_settings(&ah_for_qa);
                                let cleaned_transcript = if settings.post_process_cleanup_enabled {
                                    match run_cleanup_step(&ah_for_qa, &settings, &thread_id, &final_text_for_qa)
                                        .await
                                    {
                                        Ok(cleaned) => cleaned,
                                        Err(err) => {
                                            if let Err(e) = qa_clone.update_thread_question(
                                                &thread_id,
                                                QaThreadStatus::Error,
                                                0,
                                                None,
                                                Some(err),
                                            ) {
                                                error!("Failed to set QA thread error: {}", e);
                                            }
                                            return;
                                        }
                                    }
                                } else {
                                    final_text_for_qa.clone()
                                };

                                if cleaned_transcript.trim() != final_text_for_qa.trim() {
                                    let timestamped_cleaned = match hm_clone
                                        .get_entry_by_id(entry_id)
                                        .await
                                    {
                                        Ok(Some(_entry)) => {
                                            HistoryManager::format_initial_transcript_text(
                                                &cleaned_transcript,
                                            )
                                        }
                                        _ => cleaned_transcript.clone(),
                                    };
                                    if let Err(e) = qa_clone
                                        .set_transcript_text(entry_id, &timestamped_cleaned)
                                    {
                                        error!("Failed to update cleaned transcript: {}", e);
                                    }
                                }

                                if let Err(e) = qa_clone.clear_pending_questions(&thread_id) {
                                    error!("Failed to clear pending questions: {}", e);
                                }

                                if !settings.post_process_qa_enabled {
                                    let _ = qa_clone.update_thread_question(
                                        &thread_id,
                                        QaThreadStatus::ReadyForFinal,
                                        0,
                                        None,
                                        None,
                                    );

                                    let report_transcript = if settings.post_process_cleanup_enabled {
                                        match run_cleanup_step(
                                            &ah_for_qa,
                                            &settings,
                                            &thread_id,
                                            &cleaned_transcript,
                                        )
                                        .await
                                        {
                                            Ok(cleaned) => cleaned,
                                            Err(err) => {
                                                if let Err(e) = qa_clone.update_thread_question(
                                                    &thread_id,
                                                    QaThreadStatus::Error,
                                                    0,
                                                    None,
                                                    Some(err),
                                                ) {
                                                    error!("Failed to set QA thread error: {}", e);
                                                }
                                                return;
                                            }
                                        }
                                    } else {
                                        cleaned_transcript.clone()
                                    };

                                    let final_result = run_report_step(
                                        &ah_for_qa,
                                        &settings,
                                        &thread_id,
                                        &cleaned_transcript,
                                        &report_transcript,
                                        &[],
                                    )
                                    .await;
                                    match final_result {
                                        Ok(narrative) => {
                                            if let Err(e) =
                                                qa_clone.set_draft_narrative(&thread_id, narrative)
                                            {
                                                error!("Failed to set draft narrative: {}", e);
                                            }
                                        }
                                        Err(err) => {
                                            if let Err(e) = qa_clone.update_thread_question(
                                                &thread_id,
                                                QaThreadStatus::Error,
                                                0,
                                                None,
                                                Some(err),
                                            ) {
                                                error!("Failed to set QA thread error: {}", e);
                                            }
                                        }
                                    }
                                    return;
                                }

                                let question_result = run_question_step(
                                    &ah_for_qa,
                                    &settings,
                                    &thread_id,
                                    &cleaned_transcript,
                                    &[],
                                )
                                .await;

                                match question_result {
                                    Ok(output) if output.questions.is_empty() => {
                                        let _ = qa_clone.update_thread_question(
                                            &thread_id,
                                            QaThreadStatus::ReadyForFinal,
                                            0,
                                            None,
                                            None,
                                        );

                                        let report_transcript = if settings.post_process_cleanup_enabled {
                                            match run_cleanup_step(
                                                &ah_for_qa,
                                                &settings,
                                                &thread_id,
                                                &cleaned_transcript,
                                            )
                                            .await
                                            {
                                                Ok(cleaned) => cleaned,
                                                Err(err) => {
                                                    if let Err(e) = qa_clone.update_thread_question(
                                                        &thread_id,
                                                        QaThreadStatus::Error,
                                                        0,
                                                        None,
                                                        Some(err),
                                                    ) {
                                                        error!("Failed to set QA thread error: {}", e);
                                                    }
                                                    return;
                                                }
                                            }
                                        } else {
                                            cleaned_transcript.clone()
                                        };

                                        let final_result = run_report_step(
                                            &ah_for_qa,
                                            &settings,
                                            &thread_id,
                                            &cleaned_transcript,
                                            &report_transcript,
                                            &[],
                                        )
                                        .await;
                                        match final_result {
                                            Ok(narrative) => {
                                                if let Err(e) = qa_clone.set_draft_narrative(
                                                    &thread_id,
                                                    narrative,
                                                ) {
                                                    error!("Failed to set draft narrative: {}", e);
                                                }
                                            }
                                            Err(err) => {
                                                if let Err(e) = qa_clone.update_thread_question(
                                                    &thread_id,
                                                    QaThreadStatus::Error,
                                                    0,
                                                    None,
                                                    Some(err),
                                                ) {
                                                    error!("Failed to set QA thread error: {}", e);
                                                }
                                            }
                                        }
                                    }
                                    Ok(output) => {
                                        let inserted = match qa_clone.insert_pending_questions(
                                            &thread_id,
                                            &output.questions,
                                        ) {
                                            Ok(inserted) => inserted,
                                            Err(err) => {
                                                let _ = qa_clone.update_thread_question(
                                                    &thread_id,
                                                    QaThreadStatus::Error,
                                                    0,
                                                    None,
                                                    Some(err.to_string()),
                                                );
                                                return;
                                            }
                                        };

                                        let next_question = inserted.first().cloned().or_else(|| {
                                            qa_clone.next_unanswered_question(&thread_id).ok().flatten()
                                        });

                                        let tts_prefetch_manager =
                                            ah_for_qa.state::<Arc<TtsManager>>().inner().clone();
                                        for pending in &inserted {
                                            tts_prefetch_manager.enqueue_question_audio_prefetch(
                                                &thread_id,
                                                &pending.question,
                                            );
                                        }

                                        if let Some(next_question) = next_question {
                                            if let Err(e) = qa_clone.update_thread_question(
                                                &thread_id,
                                                QaThreadStatus::NeedsAnswer,
                                                next_question.order_index,
                                                Some(next_question.question.clone()),
                                                None,
                                            ) {
                                                error!("Failed to update QA thread question: {}", e);
                                            } else {
                                                play_notification_ding(&ah_for_qa);
                                            }
                                        }
                                    }
                                    Err(err) => {
                                        if let Err(e) = qa_clone.update_thread_question(
                                            &thread_id,
                                            QaThreadStatus::Error,
                                            0,
                                            None,
                                            Some(err),
                                        ) {
                                            error!("Failed to set QA thread error: {}", e);
                                        }
                                    }
                                }
                            });

                            if qa_thread_id.is_none() {
                                // Paste the final text (either processed or original)
                                let ah_clone = ah.clone();
                                let paste_time = Instant::now();
                                ah.run_on_main_thread(move || {
                                    match utils::paste(final_text, ah_clone.clone()) {
                                        Ok(()) => debug!(
                                            "Text pasted successfully in {:?}",
                                            paste_time.elapsed()
                                        ),
                                        Err(e) => error!("Failed to paste transcription: {}", e),
                                    }
                                    // Hide the overlay after transcription is complete
                                    utils::hide_recording_overlay(&ah_clone);
                                    set_idle_like_tray_icon(&ah_clone);
                                })
                                .unwrap_or_else(|e| {
                                    error!("Failed to run paste on main thread: {:?}", e);
                                    utils::hide_recording_overlay(&ah);
                                    set_idle_like_tray_icon(&ah);
                                });
                            } else {
                                utils::hide_recording_overlay(&ah);
                                set_idle_like_tray_icon(&ah);
                            }
                        } else {
                            utils::hide_recording_overlay(&ah);
                            set_idle_like_tray_icon(&ah);
                        }
                    }
                    Err(err) => {
                        debug!("Global Shortcut Transcription error: {}", err);
                        utils::hide_recording_overlay(&ah);
                        set_idle_like_tray_icon(&ah);
                    }
                }
            } else {
                debug!("No samples retrieved from recording stop");
                utils::hide_recording_overlay(&ah);
                set_idle_like_tray_icon(&ah);
            }

            // Clear toggle state now that transcription is complete
            if let Ok(mut states) = ah.state::<ManagedToggleState>().lock() {
                states.active_toggles.insert(binding_id, false);
            }
        });

        debug!(
            "TranscribeAction::stop completed in {:?}",
            stop_time.elapsed()
        );
    }
}

// Cancel Action
struct CancelAction;

impl ShortcutAction for CancelAction {
    fn start(&self, app: &AppHandle, _binding_id: &str, _shortcut_str: &str) {
        utils::cancel_current_operation(app);
    }

    fn stop(&self, _app: &AppHandle, _binding_id: &str, _shortcut_str: &str) {
        // Nothing to do on stop for cancel
    }
}

// Test Action
struct TestAction;

impl ShortcutAction for TestAction {
    fn start(&self, app: &AppHandle, binding_id: &str, shortcut_str: &str) {
        log::info!(
            "Shortcut ID '{}': Started - {} (App: {})", // Changed "Pressed" to "Started" for consistency
            binding_id,
            shortcut_str,
            app.package_info().name
        );
    }

    fn stop(&self, app: &AppHandle, binding_id: &str, shortcut_str: &str) {
        log::info!(
            "Shortcut ID '{}': Stopped - {} (App: {})", // Changed "Released" to "Stopped" for consistency
            binding_id,
            shortcut_str,
            app.package_info().name
        );
    }
}

// Static Action Map
pub static ACTION_MAP: Lazy<HashMap<String, Arc<dyn ShortcutAction>>> = Lazy::new(|| {
    let mut map = HashMap::new();
    map.insert(
        "transcribe".to_string(),
        Arc::new(TranscribeAction) as Arc<dyn ShortcutAction>,
    );
    map.insert(
        "cancel".to_string(),
        Arc::new(CancelAction) as Arc<dyn ShortcutAction>,
    );
    map.insert(
        "test".to_string(),
        Arc::new(TestAction) as Arc<dyn ShortcutAction>,
    );
    map
});
