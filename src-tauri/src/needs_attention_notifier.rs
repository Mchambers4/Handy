use crate::audio_feedback;
use crate::settings;
use log::warn;
use serde::{Deserialize, Serialize};
use std::fs;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::AppHandle;
use tauri::Manager;

const BASE_DELAY_SECONDS: u64 = 45;
const MAX_DELAY_SECONDS: u64 = 30 * 60;
const STATE_FILE_NAME: &str = "needs_attention_backoff.json";

#[derive(Clone, Debug, Serialize, Deserialize)]
struct BackoffState {
    next_allowed_at_epoch_seconds: i64,
    current_delay_seconds: u64,
}

impl Default for BackoffState {
    fn default() -> Self {
        Self {
            next_allowed_at_epoch_seconds: 0,
            current_delay_seconds: 0,
        }
    }
}

#[derive(Default)]
struct RuntimeState {
    loaded: bool,
    state: BackoffState,
}

static NOTIFIER_STATE: Mutex<RuntimeState> = Mutex::new(RuntimeState {
    loaded: false,
    state: BackoffState {
        next_allowed_at_epoch_seconds: 0,
        current_delay_seconds: 0,
    },
});

fn now_epoch_seconds() -> i64 {
    match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(duration) => duration.as_secs() as i64,
        Err(_) => 0,
    }
}

fn state_file_path(app: &AppHandle) -> Option<std::path::PathBuf> {
    let app_data_dir = app.path().app_data_dir().ok()?;
    Some(app_data_dir.join(STATE_FILE_NAME))
}

fn load_state_from_disk(app: &AppHandle) -> BackoffState {
    let Some(path) = state_file_path(app) else {
        return BackoffState::default();
    };

    let data = match fs::read_to_string(path) {
        Ok(contents) => contents,
        Err(_) => return BackoffState::default(),
    };

    serde_json::from_str::<BackoffState>(&data).unwrap_or_default()
}

fn save_state_to_disk(app: &AppHandle, state: &BackoffState) {
    let Some(path) = state_file_path(app) else {
        return;
    };

    if let Some(parent) = path.parent() {
        if let Err(err) = fs::create_dir_all(parent) {
            warn!("Failed to create notifier state dir: {}", err);
            return;
        }
    }

    let serialized = match serde_json::to_string(state) {
        Ok(value) => value,
        Err(err) => {
            warn!("Failed to serialize needs-attention backoff state: {}", err);
            return;
        }
    };

    if let Err(err) = fs::write(path, serialized) {
        warn!("Failed to persist needs-attention backoff state: {}", err);
    }
}

fn advance_delay(previous_delay: u64) -> u64 {
    if previous_delay == 0 {
        return BASE_DELAY_SECONDS;
    }

    previous_delay.saturating_mul(2).min(MAX_DELAY_SECONDS)
}

pub fn maybe_notify_needs_attention(app: &AppHandle, has_needs_attention: bool) {
    let mut runtime = match NOTIFIER_STATE.lock() {
        Ok(guard) => guard,
        Err(_) => return,
    };

    if !runtime.loaded {
        runtime.state = load_state_from_disk(app);
        runtime.loaded = true;
    }

    if !has_needs_attention {
        if runtime.state.next_allowed_at_epoch_seconds != 0
            || runtime.state.current_delay_seconds != 0
        {
            runtime.state = BackoffState::default();
            save_state_to_disk(app, &runtime.state);
        }
        return;
    }

    let now = now_epoch_seconds();

    if now < runtime.state.next_allowed_at_epoch_seconds {
        return;
    }

    let settings = settings::get_settings(app);
    if settings.qa_notification_sound_enabled {
        audio_feedback::play_notification_ding(app);
    }

    let next_delay = advance_delay(runtime.state.current_delay_seconds);
    runtime.state.current_delay_seconds = next_delay;
    runtime.state.next_allowed_at_epoch_seconds = now.saturating_add(next_delay as i64);

    save_state_to_disk(app, &runtime.state);
}
