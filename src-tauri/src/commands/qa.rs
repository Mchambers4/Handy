use crate::actions::{
    ensure_thread_audio_mode_initialized, rerun_cleanup_after_transcript_append,
    resolve_or_generate_cleanup_transcript, run_question_step,
    run_report_step,
};
use crate::managers::history::HistoryManager;
use crate::managers::qa::{
    ActiveThreadState, QAManager, QaAnswerState, QaThreadDetail, QaThreadStatus,
};
use crate::managers::tts::TtsManager;
use crate::settings::get_settings;
use crate::tray::set_idle_like_tray_icon;
use serde::{Deserialize, Serialize};
use specta::Type;
use std::collections::HashSet;
use log::{debug, warn};
use std::sync::Arc;
use tauri::{AppHandle, Manager, State};

#[derive(Clone, Debug, Serialize, Deserialize, Type)]
pub struct QuickHotkeyInterviewActivationPayload {
    pub recording_id: i64,
    pub qa_thread_id: String,
    pub source: String,
}

#[tauri::command]
#[specta::specta]
pub async fn get_qa_thread(
    _app: AppHandle,
    qa_manager: State<'_, Arc<QAManager>>,
    thread_id: String,
) -> Result<QaThreadDetail, String> {
    qa_manager
        .get_thread_detail(&thread_id)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "QA thread not found".to_string())
}


#[tauri::command]
#[specta::specta]
pub async fn arm_qa_answer_thread(
    app: AppHandle,
    qa_manager: State<'_, Arc<QAManager>>,
    tts_manager: State<'_, Arc<TtsManager>>,
    thread_id: String,
) -> Result<(), String> {
    let thread = qa_manager
        .get_thread_detail(&thread_id)
        .map_err(|e| e.to_string())?;

    if thread.is_none() {
        return Err("QA thread not found".to_string());
    }

    let qa_state = app.state::<QaAnswerState>();
    let should_play_question = qa_state.get_active().as_deref() != Some(thread_id.as_str());
    qa_state.set_active(thread_id.clone());

    if let Some(active_thread) = qa_state.get_active() {
        ensure_thread_audio_mode_initialized(&app, &active_thread);
    }

    let current_or_next_question = thread
        .as_ref()
        .and_then(|detail| detail.current_question.clone())
        .filter(|question| !question.trim().is_empty())
        .or_else(|| {
            qa_manager
                .next_unanswered_question(&thread_id)
                .ok()
                .flatten()
                .map(|pending| pending.question)
                .filter(|question| !question.trim().is_empty())
        });

    if should_play_question {
        if let Some(question) = current_or_next_question {
        let thread_id_owned = thread_id.clone();
        let tts_manager = tts_manager.inner().clone();
        std::thread::spawn(move || {
            if let Err(err) = tts_manager.speak_cached_or_fetch_question(&thread_id_owned, &question)
            {
                debug!("Current-question TTS playback skipped/failed: {}", err);
            }
        });
        }
    }

    Ok(())
}

#[tauri::command]
#[specta::specta]
pub async fn set_active_thread(
    app: AppHandle,
    qa_manager: State<'_, Arc<QAManager>>,
    thread_id: String,
) -> Result<(), String> {
    let thread = qa_manager
        .get_thread_detail(&thread_id)
        .map_err(|e| e.to_string())?;

    if thread.is_none() {
        return Err("QA thread not found".to_string());
    }

    let active_state = app.state::<ActiveThreadState>();
    active_state.set_active(thread_id);

    Ok(())
}

#[tauri::command]
#[specta::specta]
pub fn clear_active_thread(app: AppHandle) -> Result<(), String> {
    let active_state = app.state::<ActiveThreadState>();
    active_state.clear_active();
    Ok(())
}

#[tauri::command]
#[specta::specta]
pub fn clear_qa_answer_thread(app: AppHandle) -> Result<(), String> {
    let qa_state = app.state::<QaAnswerState>();
    qa_state.clear_active();
    Ok(())
}

#[tauri::command]
#[specta::specta]
pub async fn submit_qa_text_answer(
    app: AppHandle,
    history_manager: State<'_, Arc<HistoryManager>>,
    qa_manager: State<'_, Arc<QAManager>>,
    tts_manager: State<'_, Arc<TtsManager>>,
    thread_id: String,
    answer: String,
    pending_question_id: Option<i64>,
) -> Result<(), String> {
    let trimmed_answer = answer.trim().to_string();
    if trimmed_answer.is_empty() {
        return Err("Answer cannot be empty".to_string());
    }

    let thread_record = qa_manager
        .get_thread_record(&thread_id)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "QA thread not found".to_string())?;

    let pending_question = if let Some(requested_pending_question_id) = pending_question_id {
        qa_manager
            .list_pending_questions(&thread_id)
            .map_err(|e| e.to_string())?
            .into_iter()
            .find(|question| question.id == requested_pending_question_id)
            .ok_or_else(|| "Requested question not found".to_string())?
    } else {
        qa_manager
            .next_unanswered_question(&thread_id)
            .map_err(|e| e.to_string())?
            .ok_or_else(|| "No pending question to answer".to_string())?
    };

    let question = pending_question.question.clone();

    let inserted = qa_manager
        .insert_qa_entry(
            &thread_id,
            pending_question.order_index,
            Some(pending_question.id),
            &question,
            &trimmed_answer,
        )
        .map_err(|e| e.to_string())?;

    if inserted {
        let raw_block = QAManager::format_qa_append_block(&question, &trimmed_answer);
        qa_manager
            .append_to_transcript(thread_record.transcript_id, &raw_block)
            .map_err(|e| e.to_string())?;

        let settings = get_settings(&app);
        if let Err(err) = rerun_cleanup_after_transcript_append(
            &app,
            &settings,
            history_manager.inner().as_ref(),
            qa_manager.inner().as_ref(),
            &thread_id,
            thread_record.transcript_id,
        )
        .await
        {
            warn!(
                "Cleanup rerun failed after submit_qa_text_answer append for transcript {}: {}",
                thread_record.transcript_id, err
            );
        }
    }

    qa_manager
        .mark_pending_question_answered(&thread_id, pending_question.id)
        .map_err(|e| e.to_string())?;

    tts_manager.delete_question_audio_cache(&thread_id, &question);

    let next_pending = qa_manager
        .next_unanswered_question(&thread_id)
        .map_err(|e| e.to_string())?;
    let ready_for_final = next_pending.is_none();
    let thread_status = if ready_for_final {
        QaThreadStatus::ReadyForFinal
    } else {
        QaThreadStatus::NeedsAnswer
    };

    if ready_for_final {
        app.state::<QaAnswerState>().clear_active();
    }

    qa_manager
        .update_thread_question(
            &thread_id,
            thread_status,
            next_pending
                .as_ref()
                .map(|question| question.order_index)
                .unwrap_or(pending_question.order_index),
            next_pending
                .as_ref()
                .map(|question| question.question.clone()),
            None,
        )
        .map_err(|e| e.to_string())?;

    set_idle_like_tray_icon(&app);
    Ok(())
}

#[tauri::command]
#[specta::specta]
pub async fn rerun_qa_thread(
    app: AppHandle,
    history_manager: State<'_, Arc<HistoryManager>>,
    qa_manager: State<'_, Arc<QAManager>>,
    thread_id: String,
) -> Result<(), String> {
    let thread = qa_manager
        .get_thread_record(&thread_id)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "QA thread not found".to_string())?;

    if thread.status != QaThreadStatus::Captured && thread.status != QaThreadStatus::Error {
        return Ok(());
    }

    let transcript_text = qa_manager
        .get_transcript_text(thread.transcript_id)
        .map_err(|e| e.to_string())?;
    let qa_entries = qa_manager
        .list_entries_for_thread(&thread_id)
        .map_err(|e| e.to_string())?;

    let settings = get_settings(&app);

    qa_manager
        .update_thread_question(
            &thread_id,
            QaThreadStatus::Captured,
            thread.step_index,
            None,
            None,
        )
        .map_err(|e| e.to_string())?;

    if let Err(e) = qa_manager.clear_pending_questions(&thread_id) {
        return Err(e.to_string());
    }

    let cleanup_context = resolve_or_generate_cleanup_transcript(
        &app,
        &settings,
        history_manager.inner().as_ref(),
        &thread_id,
        thread.transcript_id,
        &transcript_text,
        &qa_entries,
    )
    .await
    .map_err(|err| err.to_string())?;
    let cleaned_transcript = cleanup_context.cleaned_transcript;
    let transcript_json = cleanup_context.transcript_json;

    let question_result = run_question_step(
        &app,
        &settings,
        &thread_id,
        &transcript_text,
        &cleaned_transcript,
        transcript_json.as_deref(),
        &qa_entries,
    )
    .await;

    match question_result {
        Ok(output) if output.questions.is_empty() => {
            let _ = qa_manager.update_thread_question(
                &thread_id,
                QaThreadStatus::ReadyForFinal,
                thread.step_index,
                None,
                None,
            );

            if settings.auto_ai_pipeline_enabled {
                let report_transcript = cleaned_transcript.clone();

                let final_result = run_report_step(
                    &app,
                    &settings,
                    &thread_id,
                    &transcript_text,
                    &report_transcript,
                    transcript_json.as_deref(),
                    &qa_entries,
                )
                .await;
                match final_result {
                    Ok(narrative) => qa_manager
                        .set_draft_narrative(&thread_id, narrative)
                        .map_err(|e| e.to_string())?,
                    Err(err) => qa_manager
                        .update_thread_question(
                            &thread_id,
                            QaThreadStatus::Error,
                            thread.step_index,
                            None,
                            Some(err),
                        )
                        .map_err(|e| e.to_string())?,
                }
            }
        }
        Ok(output) => {
            let inserted = qa_manager
                .insert_pending_questions(&thread_id, &output.questions)
                .map_err(|e| e.to_string())?;

            let tts_manager = app
                .state::<Arc<crate::managers::tts::TtsManager>>()
                .inner()
                .clone();
            for pending in &inserted {
                tts_manager.enqueue_question_audio_prefetch(&thread_id, &pending.question);
            }

            let next_question = inserted.first().cloned();
            qa_manager
                .update_thread_question(
                    &thread_id,
                    QaThreadStatus::NeedsAnswer,
                    next_question
                        .as_ref()
                        .map(|question| question.order_index)
                        .unwrap_or(thread.step_index),
                    next_question.map(|question| question.question),
                    None,
                )
                .map_err(|e| e.to_string())?
        }
        Err(err) => qa_manager
            .update_thread_question(
                &thread_id,
                QaThreadStatus::Error,
                thread.step_index,
                None,
                Some(err),
            )
            .map_err(|e| e.to_string())?,
    }

    set_idle_like_tray_icon(&app);
    Ok(())
}

#[tauri::command]
#[specta::specta]
pub async fn regenerate_qa_questions(
    app: AppHandle,
    history_manager: State<'_, Arc<HistoryManager>>,
    qa_manager: State<'_, Arc<QAManager>>,
    thread_id: String,
) -> Result<(), String> {
    let thread = qa_manager
        .get_thread_record(&thread_id)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "QA thread not found".to_string())?;

    let transcript_text = qa_manager
        .get_transcript_text(thread.transcript_id)
        .map_err(|e| e.to_string())?;
    let qa_entries = qa_manager
        .list_entries_for_thread(&thread_id)
        .map_err(|e| e.to_string())?;

    let settings = get_settings(&app);
    let cleanup_context = resolve_or_generate_cleanup_transcript(
        &app,
        &settings,
        history_manager.inner().as_ref(),
        &thread_id,
        thread.transcript_id,
        &transcript_text,
        &qa_entries,
    )
    .await
    .map_err(|err| err.to_string())?;
    let cleaned_transcript = cleanup_context.cleaned_transcript;
    let transcript_json = cleanup_context.transcript_json;

    qa_manager
        .clear_unanswered_questions(&thread_id)
        .map_err(|e| e.to_string())?;

    let question_result = run_question_step(
        &app,
        &settings,
        &thread_id,
        &transcript_text,
        &cleaned_transcript,
        transcript_json.as_deref(),
        &qa_entries,
    )
    .await;

    match question_result {
        Ok(output) if output.questions.is_empty() => {
            qa_manager
                .update_thread_question(
                    &thread_id,
                    QaThreadStatus::ReadyForFinal,
                    thread.step_index,
                    None,
                    None,
                )
                .map_err(|e| e.to_string())?;

            if settings.auto_ai_pipeline_enabled {
                let report_transcript = cleaned_transcript.clone();

                let narrative = run_report_step(
                    &app,
                    &settings,
                    &thread_id,
                    &transcript_text,
                    &report_transcript,
                    transcript_json.as_deref(),
                    &qa_entries,
                )
                .await
                .map_err(|err| err.to_string())?;

                qa_manager
                    .set_draft_narrative(&thread_id, narrative)
                    .map_err(|e| e.to_string())?;
            }
        }
        Ok(output) => {
            let answered_questions: HashSet<String> = qa_entries
                .iter()
                .map(|entry| entry.question.trim().to_ascii_lowercase())
                .collect();

            let filtered_questions: Vec<_> = output
                .questions
                .into_iter()
                .filter(|question| {
                    !answered_questions.contains(&question.question.trim().to_ascii_lowercase())
                })
                .collect();

            if filtered_questions.is_empty() {
                qa_manager
                    .update_thread_question(
                        &thread_id,
                        QaThreadStatus::ReadyForFinal,
                        thread.step_index,
                        None,
                        None,
                    )
                    .map_err(|e| e.to_string())?;

                if settings.auto_ai_pipeline_enabled {
                    let report_transcript = cleaned_transcript.clone();

                    let narrative = run_report_step(
                        &app,
                        &settings,
                        &thread_id,
                        &transcript_text,
                        &report_transcript,
                        transcript_json.as_deref(),
                        &qa_entries,
                    )
                    .await
                    .map_err(|err| err.to_string())?;

                    qa_manager
                        .set_draft_narrative(&thread_id, narrative)
                        .map_err(|e| e.to_string())?;
                }

                return Ok(());
            }

            let _ = qa_manager
                .insert_pending_questions(&thread_id, &filtered_questions)
                .map_err(|e| e.to_string())?;

            let tts_manager = app
                .state::<Arc<crate::managers::tts::TtsManager>>()
                .inner()
                .clone();
            for question in &filtered_questions {
                tts_manager.enqueue_question_audio_prefetch(&thread_id, &question.question);
            }

            let next_question = qa_manager
                .next_unanswered_question(&thread_id)
                .map_err(|e| e.to_string())?;

            if let Some(next_question) = next_question {
                qa_manager
                    .update_thread_question(
                        &thread_id,
                        QaThreadStatus::NeedsAnswer,
                        next_question.order_index,
                        Some(next_question.question),
                        None,
                    )
                    .map_err(|e| e.to_string())?;
            }
        }
        Err(err) => qa_manager
            .update_thread_question(
                &thread_id,
                QaThreadStatus::Error,
                thread.step_index,
                None,
                Some(err),
            )
            .map_err(|e| e.to_string())?,
    }

    set_idle_like_tray_icon(&app);
    Ok(())
}

#[tauri::command]
#[specta::specta]
pub async fn regenerate_qa_narrative(
    app: AppHandle,
    history_manager: State<'_, Arc<HistoryManager>>,
    qa_manager: State<'_, Arc<QAManager>>,
    thread_id: String,
) -> Result<(), String> {
    let thread = qa_manager
        .get_thread_record(&thread_id)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "QA thread not found".to_string())?;

    qa_manager
        .update_thread_question(
            &thread_id,
            QaThreadStatus::Captured,
            thread.step_index,
            None,
            None,
        )
        .map_err(|e| e.to_string())?;

    let regenerate_result = async {
        let transcript_text = qa_manager
            .get_transcript_text(thread.transcript_id)
            .map_err(|e| e.to_string())?;
        let qa_entries = qa_manager
            .list_entries_for_thread(&thread_id)
            .map_err(|e| e.to_string())?;

        let settings = get_settings(&app);
        let cleanup_context = resolve_or_generate_cleanup_transcript(
            &app,
            &settings,
            history_manager.inner().as_ref(),
            &thread_id,
            thread.transcript_id,
            &transcript_text,
            &qa_entries,
        )
        .await
        .map_err(|err| err.to_string())?;
        let report_transcript = cleanup_context.cleaned_transcript;
        let transcript_json = cleanup_context.transcript_json;

        let narrative = run_report_step(
            &app,
            &settings,
            &thread_id,
            &transcript_text,
            &report_transcript,
            transcript_json.as_deref(),
            &qa_entries,
        )
        .await
        .map_err(|err| err)?;

        qa_manager
            .set_draft_narrative(&thread_id, narrative)
            .map_err(|e| e.to_string())?;

        Ok::<(), String>(())
    }
    .await;

    if let Err(err) = regenerate_result {
        let _ = qa_manager.update_thread_question(
            &thread_id,
            QaThreadStatus::Error,
            thread.step_index,
            None,
            Some(err.clone()),
        );
        return Err(err);
    }

    set_idle_like_tray_icon(&app);
    Ok(())
}
