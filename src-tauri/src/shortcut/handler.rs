//! Shared shortcut event handling logic
//!
//! This module contains the common logic for handling shortcut events,
//! used by both the Tauri and handy-keys implementations.

use log::{debug, warn};
use std::sync::Arc;
use tauri::{AppHandle, Manager};

use crate::actions::mark_thread_audio_mode_hotkey;
use crate::actions::maybe_speak_current_question_for_thread;
use crate::actions::ACTION_MAP;
use crate::commands::qa::QuickHotkeyInterviewActivationPayload;
use crate::emit_quick_hotkey_interview_activate;
use crate::emit_quick_hotkey_interview_deactivate;
use crate::focus_main_window;
use crate::managers::audio::AudioRecordingManager;
use crate::managers::history::HistoryManager;
use crate::managers::qa::{ActiveThreadState, QaAnswerState};
use crate::settings::get_settings;
use crate::ManagedShortcutPressState;
use crate::ManagedToggleState;

const QUICK_TAP_THRESHOLD_MS: u128 = 250;
const QUICK_TAP_DEDUPE_WINDOW_MS: u128 = 800;

fn remember_press_time(app: &AppHandle, binding_id: &str) {
    if let Ok(mut states) = app.state::<ManagedShortcutPressState>().lock() {
        states
            .pressed_at
            .insert(binding_id.to_string(), std::time::Instant::now());
        states.hold_started.remove(binding_id);
    }
}

fn mark_hold_started_if_pressed(app: &AppHandle, binding_id: &str) -> bool {
    if let Ok(mut states) = app.state::<ManagedShortcutPressState>().lock() {
        if states.pressed_at.contains_key(binding_id) && !states.hold_started.contains(binding_id) {
            states.hold_started.insert(binding_id.to_string());
            return true;
        }
    }
    false
}

fn consume_press_metadata(app: &AppHandle, binding_id: &str) -> (Option<u128>, bool) {
    if let Ok(mut states) = app.state::<ManagedShortcutPressState>().lock() {
        let duration = states
            .pressed_at
            .remove(binding_id)
            .map(|started_at| started_at.elapsed().as_millis());
        let hold_started = states.hold_started.remove(binding_id);
        return (duration, hold_started);
    }
    (None, false)
}

fn is_quick_tap(duration_ms: Option<u128>) -> bool {
    duration_ms.is_some_and(|elapsed| elapsed <= QUICK_TAP_THRESHOLD_MS)
}

fn should_emit_quick_tap_activation(app: &AppHandle, binding_id: &str) -> bool {
    if let Ok(mut states) = app.state::<ManagedShortcutPressState>().lock() {
        let now = std::time::Instant::now();
        if let Some(last) = states.last_quick_activation_at.get(binding_id) {
            if now.duration_since(*last).as_millis() < QUICK_TAP_DEDUPE_WINDOW_MS {
                return false;
            }
        }

        states
            .last_quick_activation_at
            .insert(binding_id.to_string(), now);
        return true;
    }

    true
}

fn schedule_delayed_hold_start(app: &AppHandle, binding_id: &str, hotkey_string: &str) {
    let app_handle = app.clone();
    let binding = binding_id.to_string();
    let shortcut = hotkey_string.to_string();

    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(tokio::time::Duration::from_millis(
            QUICK_TAP_THRESHOLD_MS as u64,
        ))
        .await;

        if !mark_hold_started_if_pressed(&app_handle, &binding) {
            return;
        }

        if let Some(action) = ACTION_MAP.get(&binding) {
            action.start(&app_handle, &binding, &shortcut);
        }
    });
}

fn handle_quick_tap_interview_activation(app: &AppHandle) {
    if !should_emit_quick_tap_activation(app, "transcribe") {
        debug!("Quick-tap ignored: dedupe window active");
        return;
    }

    let Some(main_window) = app.get_webview_window("main") else {
        debug!("Quick-tap ignored: main window not found");
        return;
    };

    let is_visible = main_window.is_visible().unwrap_or(true);
    if is_visible {
        if let Err(error) = main_window.hide() {
            debug!(
                "Quick-tap close skipped: failed to hide main window: {}",
                error
            );
            return;
        }

        app.state::<QaAnswerState>().clear_active();
        app.state::<ActiveThreadState>().clear_active();
        let _ = emit_quick_hotkey_interview_deactivate(app);

        #[cfg(target_os = "macos")]
        {
            let res = app.set_activation_policy(tauri::ActivationPolicy::Accessory);
            if let Err(e) = res {
                log::error!("Failed to set activation policy: {}", e);
            }
        }

        debug!("Quick-tap toggled UI: closed to tray and cleared interview state");
        return;
    }

    focus_main_window(app);

    let history_manager = app.state::<Arc<HistoryManager>>();
    let target_entry = match history_manager.get_first_needs_attention_entry() {
        Ok(Some(entry)) => entry,
        _ => {
            debug!("Quick-tap toggled UI: opened without interview target");
            return;
        }
    };

    let Some(qa_thread_id) = target_entry.qa_thread_id else {
        debug!("Quick-tap no-op: target missing qa_thread_id");
        return;
    };

    mark_thread_audio_mode_hotkey(app, &qa_thread_id);
    maybe_speak_current_question_for_thread(app, &qa_thread_id);

    let payload = QuickHotkeyInterviewActivationPayload {
        recording_id: target_entry.id,
        qa_thread_id,
        source: "quick_hotkey_tap".to_string(),
    };

    debug!(
        "Quick-tap activation emitted: recording_id={} source={}",
        payload.recording_id, payload.source
    );
    let _ = emit_quick_hotkey_interview_activate(app, payload);
}

/// Handle a shortcut event from either implementation.
///
/// This function contains the shared logic for:
/// - Looking up the action in ACTION_MAP
/// - Handling the cancel binding (only fires when recording)
/// - Handling push-to-talk mode (start on press, stop on release)
/// - Handling toggle mode (toggle state on press only)
///
/// # Arguments
/// * `app` - The Tauri app handle
/// * `binding_id` - The ID of the binding (e.g., "transcribe", "cancel")
/// * `hotkey_string` - The string representation of the hotkey
/// * `is_pressed` - Whether this is a key press (true) or release (false)
pub fn handle_shortcut_event(
    app: &AppHandle,
    binding_id: &str,
    hotkey_string: &str,
    is_pressed: bool,
) {
    let settings = get_settings(app);

    let Some(action) = ACTION_MAP.get(binding_id) else {
        warn!(
            "No action defined in ACTION_MAP for shortcut ID '{}'. Shortcut: '{}', Pressed: {}",
            binding_id, hotkey_string, is_pressed
        );
        return;
    };

    let uses_ptt_gesture_routing =
        settings.push_to_talk && binding_id == "transcribe" && hotkey_string != "qa-inbox";

    if uses_ptt_gesture_routing {
        if is_pressed {
            remember_press_time(app, binding_id);
            schedule_delayed_hold_start(app, binding_id, hotkey_string);
            return;
        }

        let (duration_ms, hold_started) = consume_press_metadata(app, binding_id);
        if is_quick_tap(duration_ms) {
            debug!(
                "Gesture classified: quick_tap binding={} duration_ms={:?}",
                binding_id, duration_ms
            );
            handle_quick_tap_interview_activation(app);
            return;
        }

        if hold_started {
            debug!(
                "Gesture classified: hold binding={} duration_ms={:?}",
                binding_id, duration_ms
            );
            action.stop(app, binding_id, hotkey_string);
        } else {
            debug!(
                "Gesture release ignored: hold start never triggered binding={} duration_ms={:?}",
                binding_id, duration_ms
            );
        }
        return;
    }

    // Cancel binding: only fires when recording and key is pressed
    if binding_id == "cancel" {
        let audio_manager = app.state::<Arc<AudioRecordingManager>>();
        if audio_manager.is_recording() && is_pressed {
            action.start(app, binding_id, hotkey_string);
        }
        return;
    }

    // Push-to-talk mode: start on press, stop on release
    if settings.push_to_talk {
        if is_pressed {
            action.start(app, binding_id, hotkey_string);
        } else {
            action.stop(app, binding_id, hotkey_string);
        }
        return;
    }

    // Toggle mode: toggle state on press only
    if is_pressed {
        // Determine action and update state while holding the lock,
        // but RELEASE the lock before calling the action to avoid deadlocks.
        // (Actions may need to acquire the lock themselves, e.g., cancel_current_operation)
        let should_start: bool;
        {
            let toggle_state_manager = app.state::<ManagedToggleState>();
            let mut states = toggle_state_manager
                .lock()
                .expect("Failed to lock toggle state manager");

            let is_currently_active = states
                .active_toggles
                .entry(binding_id.to_string())
                .or_insert(false);

            should_start = !*is_currently_active;
            *is_currently_active = should_start;
        } // Lock released here

        // Now call the action without holding the lock
        if should_start {
            action.start(app, binding_id, hotkey_string);
        } else {
            action.stop(app, binding_id, hotkey_string);
        }
    }
}
