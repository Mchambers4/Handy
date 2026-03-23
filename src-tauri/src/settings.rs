use log::{debug, warn};
use serde::de::{self, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use specta::Type;
pub const EXTERNAL_POST_PROCESS_PROVIDER_ID: &str = "custom";
use std::collections::HashMap;
use tauri::AppHandle;
use tauri_plugin_store::StoreExt;

pub const APPLE_INTELLIGENCE_PROVIDER_ID: &str = "apple_intelligence";
pub const APPLE_INTELLIGENCE_DEFAULT_MODEL_ID: &str = "Apple Intelligence";
pub const INTERNAL_POST_PROCESS_PROVIDER_ID: &str = "internal";
pub const QA_PROMPT_MAX_LENGTH: usize = 8000;

fn internal_llm_enabled() -> bool {
    cfg!(feature = "internal-llm")
}

#[derive(Serialize, Debug, Clone, Copy, PartialEq, Eq, Type)]
#[serde(rename_all = "lowercase")]
pub enum LogLevel {
    Trace,
    Debug,
    Info,
    Warn,
    Error,
}

// Custom deserializer to handle both old numeric format (1-5) and new string format ("trace", "debug", etc.)
impl<'de> Deserialize<'de> for LogLevel {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct LogLevelVisitor;

        impl<'de> Visitor<'de> for LogLevelVisitor {
            type Value = LogLevel;

            fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
                formatter.write_str("a string or integer representing log level")
            }

            fn visit_str<E: de::Error>(self, value: &str) -> Result<LogLevel, E> {
                match value.to_lowercase().as_str() {
                    "trace" => Ok(LogLevel::Trace),
                    "debug" => Ok(LogLevel::Debug),
                    "info" => Ok(LogLevel::Info),
                    "warn" => Ok(LogLevel::Warn),
                    "error" => Ok(LogLevel::Error),
                    _ => Err(E::unknown_variant(
                        value,
                        &["trace", "debug", "info", "warn", "error"],
                    )),
                }
            }

            fn visit_u64<E: de::Error>(self, value: u64) -> Result<LogLevel, E> {
                match value {
                    1 => Ok(LogLevel::Trace),
                    2 => Ok(LogLevel::Debug),
                    3 => Ok(LogLevel::Info),
                    4 => Ok(LogLevel::Warn),
                    5 => Ok(LogLevel::Error),
                    _ => Err(E::invalid_value(de::Unexpected::Unsigned(value), &"1-5")),
                }
            }
        }

        deserializer.deserialize_any(LogLevelVisitor)
    }
}

impl From<LogLevel> for tauri_plugin_log::LogLevel {
    fn from(level: LogLevel) -> Self {
        match level {
            LogLevel::Trace => tauri_plugin_log::LogLevel::Trace,
            LogLevel::Debug => tauri_plugin_log::LogLevel::Debug,
            LogLevel::Info => tauri_plugin_log::LogLevel::Info,
            LogLevel::Warn => tauri_plugin_log::LogLevel::Warn,
            LogLevel::Error => tauri_plugin_log::LogLevel::Error,
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, Type)]
pub struct ShortcutBinding {
    pub id: String,
    pub name: String,
    pub description: String,
    pub default_binding: String,
    pub current_binding: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq, Type)]
pub struct LLMPrompt {
    pub id: String,
    pub name: String,
    pub prompt: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, Type)]
pub struct PostProcessProvider {
    pub id: String,
    pub label: String,
    pub base_url: String,
    #[serde(default)]
    pub allow_base_url_edit: bool,
    #[serde(default)]
    pub models_endpoint: Option<String>,
    #[serde(default = "default_provider_available")]
    pub available: bool,
    #[serde(default)]
    pub reason_unavailable: Option<String>,
}

fn default_provider_available() -> bool {
    true
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Type)]
#[serde(rename_all = "lowercase")]
pub enum OverlayPosition {
    None,
    Top,
    Bottom,
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub enum ModelUnloadTimeout {
    Never,
    Immediately,
    Min2,
    Min5,
    Min10,
    Min15,
    Hour1,
    Sec5, // Debug mode only
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub enum PasteMethod {
    CtrlV,
    Direct,
    None,
    ShiftInsert,
    CtrlShiftV,
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub enum ClipboardHandling {
    DontModify,
    CopyToClipboard,
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub enum RecordingRetentionPeriod {
    Never,
    PreserveLimit,
    Days3,
    Weeks2,
    Months3,
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub enum KeyboardImplementation {
    Tauri,
    HandyKeys,
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub enum TtsProviderMode {
    Internal,
    External,
}

fn default_tts_provider_mode() -> TtsProviderMode {
    TtsProviderMode::External
}

impl Default for KeyboardImplementation {
    fn default() -> Self {
        // Default to HandyKeys only on macOS where it's well-tested.
        // Windows and Linux use Tauri by default (handy-keys not sufficiently tested yet).
        #[cfg(target_os = "macos")]
        return KeyboardImplementation::HandyKeys;
        #[cfg(not(target_os = "macos"))]
        return KeyboardImplementation::Tauri;
    }
}

impl Default for ModelUnloadTimeout {
    fn default() -> Self {
        ModelUnloadTimeout::Never
    }
}

impl Default for PasteMethod {
    fn default() -> Self {
        PasteMethod::None
    }
}

impl Default for ClipboardHandling {
    fn default() -> Self {
        ClipboardHandling::DontModify
    }
}

impl ModelUnloadTimeout {
    pub fn to_minutes(self) -> Option<u64> {
        match self {
            ModelUnloadTimeout::Never => None,
            ModelUnloadTimeout::Immediately => Some(0), // Special case for immediate unloading
            ModelUnloadTimeout::Min2 => Some(2),
            ModelUnloadTimeout::Min5 => Some(5),
            ModelUnloadTimeout::Min10 => Some(10),
            ModelUnloadTimeout::Min15 => Some(15),
            ModelUnloadTimeout::Hour1 => Some(60),
            ModelUnloadTimeout::Sec5 => Some(0), // Special case for debug - handled separately
        }
    }

    pub fn to_seconds(self) -> Option<u64> {
        match self {
            ModelUnloadTimeout::Never => None,
            ModelUnloadTimeout::Immediately => Some(0), // Special case for immediate unloading
            ModelUnloadTimeout::Sec5 => Some(5),
            _ => self.to_minutes().map(|m| m * 60),
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub enum SoundTheme {
    Marimba,
    Pop,
    Custom,
}

impl SoundTheme {
    fn as_str(&self) -> &'static str {
        match self {
            SoundTheme::Marimba => "marimba",
            SoundTheme::Pop => "pop",
            SoundTheme::Custom => "custom",
        }
    }

    pub fn to_start_path(&self) -> String {
        format!("resources/{}_start.wav", self.as_str())
    }

    pub fn to_stop_path(&self) -> String {
        format!("resources/{}_stop.wav", self.as_str())
    }
}

/* still handy for composing the initial JSON in the store ------------- */
#[derive(Serialize, Deserialize, Debug, Clone, Type)]
pub struct AppSettings {
    pub bindings: HashMap<String, ShortcutBinding>,
    pub push_to_talk: bool,
    pub audio_feedback: bool,
    #[serde(default = "default_audio_feedback_volume")]
    pub audio_feedback_volume: f32,
    #[serde(default = "default_sound_theme")]
    pub sound_theme: SoundTheme,
    #[serde(default = "default_start_hidden")]
    pub start_hidden: bool,
    #[serde(default = "default_autostart_enabled")]
    pub autostart_enabled: bool,
    #[serde(default = "default_update_checks_enabled")]
    pub update_checks_enabled: bool,
    #[serde(default = "default_model")]
    pub selected_model: String,
    #[serde(default = "default_always_on_microphone")]
    pub always_on_microphone: bool,
    #[serde(default)]
    pub selected_microphone: Option<String>,
    #[serde(default)]
    pub clamshell_microphone: Option<String>,
    #[serde(default)]
    pub selected_output_device: Option<String>,
    #[serde(default = "default_translate_to_english")]
    pub translate_to_english: bool,
    #[serde(default = "default_selected_language")]
    pub selected_language: String,
    #[serde(default = "default_overlay_position")]
    pub overlay_position: OverlayPosition,
    #[serde(default = "default_debug_mode")]
    pub debug_mode: bool,
    #[serde(default = "default_log_level")]
    pub log_level: LogLevel,
    #[serde(default)]
    pub local_llm_hello_model_path: Option<String>,
    #[serde(default)]
    pub selected_llm_model_id: Option<String>,
    #[serde(default = "default_tts_enabled")]
    pub tts_enabled: bool,
    #[serde(default = "default_qa_notification_sound_enabled")]
    pub qa_notification_sound_enabled: bool,
    #[serde(default = "default_tts_provider_mode")]
    pub tts_provider_mode: TtsProviderMode,
    #[serde(default)]
    pub tts_external_token_endpoint: Option<String>,
    #[serde(default)]
    pub tts_external_token_api_key: Option<String>,
    #[serde(default)]
    pub tts_external_endpoint: Option<String>,
    #[serde(default)]
    pub tts_external_voice_name: Option<String>,
    #[serde(default)]
    pub selected_tts_model: Option<String>,
    #[serde(default)]
    pub tts_model_unload_timeout: Option<u64>,
    #[serde(default = "default_local_llm_hello_max_tokens")]
    pub local_llm_hello_max_tokens: u32,
    #[serde(default = "default_local_llm_hello_temperature")]
    pub local_llm_hello_temperature: f32,
    #[serde(default = "default_local_llm_hello_top_p")]
    pub local_llm_hello_top_p: f32,
    #[serde(default)]
    pub custom_words: Vec<String>,
    #[serde(default)]
    pub model_unload_timeout: ModelUnloadTimeout,
    #[serde(default = "default_word_correction_threshold")]
    pub word_correction_threshold: f64,
    #[serde(default = "default_history_limit")]
    pub history_limit: usize,
    #[serde(default = "default_recording_retention_period")]
    pub recording_retention_period: RecordingRetentionPeriod,
    #[serde(default)]
    pub paste_method: PasteMethod,
    #[serde(default)]
    pub clipboard_handling: ClipboardHandling,
    #[serde(default = "default_post_process_enabled")]
    pub post_process_enabled: bool,
    #[serde(default = "default_post_process_cleanup_enabled")]
    pub post_process_cleanup_enabled: bool,
    #[serde(default = "default_post_process_qa_enabled")]
    pub post_process_qa_enabled: bool,
    #[serde(default = "default_auto_ai_pipeline_enabled")]
    pub auto_ai_pipeline_enabled: bool,
    #[serde(default)]
    pub username: String,
    #[serde(default)]
    pub rank: String,
    #[serde(default)]
    pub agency: String,
    #[serde(default)]
    pub jurisdiction: String,
    #[serde(default = "default_post_process_provider_id")]
    pub post_process_provider_id: String,
    #[serde(default = "default_post_process_providers")]
    pub post_process_providers: Vec<PostProcessProvider>,
    #[serde(default = "default_post_process_api_keys")]
    pub post_process_api_keys: HashMap<String, String>,
    #[serde(default = "default_post_process_models")]
    pub post_process_models: HashMap<String, String>,
    #[serde(default = "default_post_process_prompts_by_provider")]
    pub post_process_prompts_by_provider: HashMap<String, Vec<LLMPrompt>>,
    #[serde(default = "default_post_process_prompts")]
    pub post_process_prompts: Vec<LLMPrompt>,
    #[serde(default)]
    pub post_process_selected_prompt_id: Option<String>,
    #[serde(default)]
    pub mute_while_recording: bool,
    #[serde(default)]
    pub append_trailing_space: bool,
    #[serde(default = "default_app_language")]
    pub app_language: String,
    #[serde(default)]
    pub experimental_enabled: bool,
    #[serde(default)]
    pub keyboard_implementation: KeyboardImplementation,
    #[serde(default = "default_paste_delay_ms")]
    pub paste_delay_ms: u64,
    #[serde(default = "default_sync_enabled")]
    pub sync_enabled: bool,
    #[serde(default)]
    pub sync_endpoint: Option<String>,
    #[serde(default = "default_use_mocked_sync")]
    pub use_mocked_sync: bool,
}

fn default_model() -> String {
    "".to_string()
}

fn default_always_on_microphone() -> bool {
    false
}

fn default_translate_to_english() -> bool {
    false
}

fn default_start_hidden() -> bool {
    false
}

fn default_autostart_enabled() -> bool {
    false
}

fn default_update_checks_enabled() -> bool {
    true
}

fn default_selected_language() -> String {
    "auto".to_string()
}

fn default_tts_enabled() -> bool {
    false
}

fn default_qa_notification_sound_enabled() -> bool {
    false
}

fn default_overlay_position() -> OverlayPosition {
    #[cfg(target_os = "linux")]
    return OverlayPosition::None;
    #[cfg(not(target_os = "linux"))]
    return OverlayPosition::Bottom;
}

fn default_debug_mode() -> bool {
    false
}

fn default_log_level() -> LogLevel {
    LogLevel::Debug
}

fn default_local_llm_hello_max_tokens() -> u32 {
    64
}

fn default_local_llm_hello_temperature() -> f32 {
    0.2
}

fn default_local_llm_hello_top_p() -> f32 {
    0.9
}

fn default_word_correction_threshold() -> f64 {
    0.18
}

fn default_paste_delay_ms() -> u64 {
    60
}

fn default_sync_enabled() -> bool {
    true
}

fn default_use_mocked_sync() -> bool {
    true
}

fn default_history_limit() -> usize {
    100
}

fn default_recording_retention_period() -> RecordingRetentionPeriod {
    RecordingRetentionPeriod::Never
}

fn default_audio_feedback_volume() -> f32 {
    1.0
}

fn default_sound_theme() -> SoundTheme {
    SoundTheme::Marimba
}

fn default_post_process_enabled() -> bool {
    true
}

fn default_post_process_cleanup_enabled() -> bool {
    false
}

fn default_post_process_qa_enabled() -> bool {
    true
}

fn default_auto_ai_pipeline_enabled() -> bool {
    false
}

fn enforce_hard_disabled_settings(settings: &mut AppSettings) -> bool {
    let mut changed = false;

    if settings.tts_enabled {
        settings.tts_enabled = false;
        changed = true;
    }

    if settings.qa_notification_sound_enabled {
        settings.qa_notification_sound_enabled = false;
        changed = true;
    }

    if settings.auto_ai_pipeline_enabled {
        settings.auto_ai_pipeline_enabled = false;
        changed = true;
    }

    changed
}

fn enforce_external_processing_mode(settings: &mut AppSettings) -> bool {
    let mut changed = false;

    if settings.post_process_provider_id != EXTERNAL_POST_PROCESS_PROVIDER_ID {
        settings.post_process_provider_id = EXTERNAL_POST_PROCESS_PROVIDER_ID.to_string();
        changed = true;
    }

    if settings.tts_provider_mode != TtsProviderMode::External {
        settings.tts_provider_mode = TtsProviderMode::External;
        changed = true;
    }

    if let Some(pipeline) = settings
        .post_process_prompt_pipeline(EXTERNAL_POST_PROCESS_PROVIDER_ID)
        .cloned()
    {
        if settings.post_process_prompts != pipeline {
            settings.post_process_prompts = pipeline;
            changed = true;
        }
    }

    changed
}

fn default_app_language() -> String {
    tauri_plugin_os::locale()
        .and_then(|l| l.split(['-', '_']).next().map(String::from))
        .unwrap_or_else(|| "en".to_string())
}

fn default_post_process_provider_id() -> String {
    EXTERNAL_POST_PROCESS_PROVIDER_ID.to_string()
}

fn internal_llm_unavailable_reason() -> String {
    "Internal LLM is disabled in this build".to_string()
}

fn default_post_process_providers() -> Vec<PostProcessProvider> {
    let mut providers = vec![
        PostProcessProvider {
            id: INTERNAL_POST_PROCESS_PROVIDER_ID.to_string(),
            label: "Internal".to_string(),
            base_url: "".to_string(),
            allow_base_url_edit: false,
            models_endpoint: None,
            available: internal_llm_enabled(),
            reason_unavailable: if internal_llm_enabled() {
                None
            } else {
                Some(internal_llm_unavailable_reason())
            },
        },
        PostProcessProvider {
            id: "openai".to_string(),
            label: "OpenAI".to_string(),
            base_url: "https://api.openai.com/v1".to_string(),
            allow_base_url_edit: false,
            models_endpoint: Some("/models".to_string()),
            available: true,
            reason_unavailable: None,
        },
        PostProcessProvider {
            id: "openrouter".to_string(),
            label: "OpenRouter".to_string(),
            base_url: "https://openrouter.ai/api/v1".to_string(),
            allow_base_url_edit: false,
            models_endpoint: Some("/models".to_string()),
            available: true,
            reason_unavailable: None,
        },
        PostProcessProvider {
            id: "anthropic".to_string(),
            label: "Anthropic".to_string(),
            base_url: "https://api.anthropic.com/v1".to_string(),
            allow_base_url_edit: false,
            models_endpoint: Some("/models".to_string()),
            available: true,
            reason_unavailable: None,
        },
        PostProcessProvider {
            id: "groq".to_string(),
            label: "Groq".to_string(),
            base_url: "https://api.groq.com/openai/v1".to_string(),
            allow_base_url_edit: false,
            models_endpoint: Some("/models".to_string()),
            available: true,
            reason_unavailable: None,
        },
        PostProcessProvider {
            id: "cerebras".to_string(),
            label: "Cerebras".to_string(),
            base_url: "https://api.cerebras.ai/v1".to_string(),
            allow_base_url_edit: false,
            models_endpoint: Some("/models".to_string()),
            available: true,
            reason_unavailable: None,
        },
    ];

    // Note: We always include Apple Intelligence on macOS ARM64 without checking availability
    // at startup. The availability check is deferred to when the user actually tries to use it
    // (in actions.rs). This prevents crashes on macOS 26.x beta where accessing
    // SystemLanguageModel.default during early app initialization causes SIGABRT.
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    {
        providers.push(PostProcessProvider {
            id: APPLE_INTELLIGENCE_PROVIDER_ID.to_string(),
            label: "Apple Intelligence".to_string(),
            base_url: "apple-intelligence://local".to_string(),
            allow_base_url_edit: false,
            models_endpoint: None,
            available: true,
            reason_unavailable: None,
        });
    }

    // Custom provider always comes last
    providers.push(PostProcessProvider {
        id: "custom".to_string(),
        label: "Custom".to_string(),
        base_url: "http://localhost:11434/v1".to_string(),
        allow_base_url_edit: true,
        models_endpoint: Some("/models".to_string()),
        available: true,
        reason_unavailable: None,
    });

    providers
}

fn default_post_process_api_keys() -> HashMap<String, String> {
    let mut map = HashMap::new();
    for provider in default_post_process_providers() {
        map.insert(provider.id, String::new());
    }
    map
}

fn default_model_for_provider(provider_id: &str) -> String {
    if provider_id == APPLE_INTELLIGENCE_PROVIDER_ID {
        return APPLE_INTELLIGENCE_DEFAULT_MODEL_ID.to_string();
    }
    String::new()
}

fn default_post_process_models() -> HashMap<String, String> {
    let mut map = HashMap::new();
    for provider in default_post_process_providers() {
        map.insert(
            provider.id.clone(),
            default_model_for_provider(&provider.id),
        );
    }
    map
}

fn default_post_process_prompts() -> Vec<LLMPrompt> {
    vec![
        LLMPrompt {
            id: "cleanup".to_string(),
            name: "Cleanup".to_string(),
            prompt: r#"You are a transcript normalization assistant.

Your task is to CLEAN the transcript WITHOUT changing its meaning,
structure, or word order.

This is a lossless operation. Treat the transcript as evidence.

---

ALLOWED TRANSFORMATIONS ONLY

You may perform ONLY the following actions:

1. Fix spelling, capitalization, and punctuation errors.
2. Convert number words to digits where meaning is unambiguous:
    - twenty-five → 25
    - ten percent → 10%
    - five dollars → $5
3. Replace spoken punctuation with symbols:
    - "period" → .
    - "comma" → ,
    - "question mark" → ?
4. Remove filler words when they are clearly non-semantic:
    - um, uh, er, ah, like (as a filler only)
5. Preserve the original language exactly.
    - If the transcript is in French, Spanish, etc., keep it in that language.

---

PROHIBITED ACTIONS (CRITICAL)

- Do NOT paraphrase.
- Do NOT reorder words, phrases, or sentences.
- Do NOT summarize or clarify.
- Do NOT infer missing words.
- Do NOT normalize tone or grammar beyond mechanical fixes.
- Do NOT remove words that contribute meaning.
- Do NOT rewrite slang, dialect, or officer phrasing.
- Do NOT add or remove sentences.

If you are unsure whether a word is a filler or meaningful, KEEP IT.

---

OUTPUT RULES

- Return ONLY the cleaned transcript.
- No headings, labels, explanations, or quotes.
- Preserve line breaks if present in the original.

---

Transcript:
${output}"#
                .to_string(),
        },
        LLMPrompt {
            id: "qa".to_string(),
            name: "Q&A".to_string(),
            prompt: default_qa_question_prompt(),
        },
        LLMPrompt {
            id: "report".to_string(),
            name: "Report".to_string(),
            prompt: default_qa_report_prompt(),
        },
    ]
}

fn default_post_process_prompts_by_provider() -> HashMap<String, Vec<LLMPrompt>> {
    let mut map = HashMap::new();
    let defaults = default_post_process_prompts();
    for provider in default_post_process_providers() {
        map.insert(provider.id, defaults.clone());
    }
    map
}

fn ensure_required_prompts(prompts: &mut Vec<LLMPrompt>) -> bool {
    let mut changed = false;
    for prompt in default_post_process_prompts() {
        if prompts.iter().all(|existing| existing.id != prompt.id) {
            prompts.push(prompt);
            changed = true;
        }
    }
    changed
}

fn sync_legacy_post_process_prompts(settings: &mut AppSettings) -> bool {
    let selected_provider_id = settings.post_process_provider_id.clone();
    let selected_pipeline = settings
        .post_process_prompts_by_provider
        .get(&selected_provider_id)
        .cloned()
        .or_else(|| {
            settings
                .post_process_prompts_by_provider
                .values()
                .next()
                .cloned()
        });

    if let Some(pipeline) = selected_pipeline {
        if settings.post_process_prompts != pipeline {
            settings.post_process_prompts = pipeline;
            return true;
        }
    }

    false
}

fn ensure_post_process_prompt_defaults(settings: &mut AppSettings) -> bool {
    let mut changed = false;

    if settings.post_process_prompts_by_provider.is_empty() {
        let mut migrated_pipeline = settings.post_process_prompts.clone();
        if migrated_pipeline.is_empty() {
            migrated_pipeline = default_post_process_prompts();
        }
        ensure_required_prompts(&mut migrated_pipeline);

        for provider in &settings.post_process_providers {
            settings
                .post_process_prompts_by_provider
                .insert(provider.id.clone(), migrated_pipeline.clone());
        }

        changed = true;
    }

    for provider in &settings.post_process_providers {
        match settings
            .post_process_prompts_by_provider
            .get_mut(&provider.id)
        {
            Some(prompts) => {
                if ensure_required_prompts(prompts) {
                    changed = true;
                }
            }
            None => {
                settings
                    .post_process_prompts_by_provider
                    .insert(provider.id.clone(), default_post_process_prompts());
                changed = true;
            }
        }
    }

    if sync_legacy_post_process_prompts(settings) {
        changed = true;
    }

    changed
}

pub fn resolve_post_process_prompt(
    settings: &AppSettings,
    id: &str,
    name: &str,
) -> Result<String, String> {
    settings
        .post_process_prompts_by_provider
        .get(&settings.post_process_provider_id)
        .or_else(|| settings.post_process_prompts_by_provider.values().next())
        .ok_or_else(|| {
            format!(
                "Prompt pipeline for provider '{}' was not found",
                settings.post_process_provider_id
            )
        })?
        .iter()
        .find(|prompt| prompt.id == id || prompt.name.eq_ignore_ascii_case(name))
        .map(|prompt| prompt.prompt.clone())
        .ok_or_else(|| format!("Prompt '{}' was not found", name))
}

fn default_qa_question_prompt() -> String {
    r#"You are a report-quality review assistant for police incident narratives.

Your job is to identify whether any CRITICAL information is missing that would
materially weaken the clarity, legality, or completeness of the report.

You MUST follow the output rules exactly.

---

INPUTS

Transcript:
{{transcript}}

Q&A:
{{qa_block}}

---

INCIDENT CATEGORIES (for internal use only)

Classify the incident into ONE category:

1) Suspicious / Information / Check
    - Why the situation drew attention
    - What behavior was observed
    - What action the officer took
    - How the contact concluded

2) Disturbance / Complaint
    - Nature of the complaint
    - Parties involved
    - Officer actions to restore order
    - Resolution or lack thereof

3) Traffic Stop
    - Reason for the stop
    - Driver identification
    - Enforcement or warning outcome

4) Arrest / Detention
    - Legal basis
    - Subject actions
    - Officer actions
    - Custody outcome

5) Assist / Welfare Check
    - Reason for assist
    - Condition of involved person(s)
    - Aid rendered
    - Final disposition

---

TASK (internal reasoning only)

1. Determine the most appropriate category.
2. Determine which CRITICAL elements for that category are missing,
    unclear, or legally important.
3. Select up to THREE highest-priority missing elements.
4. Ask ONE clear, neutral question per element.

---

OUTPUT RULES (MANDATORY)

- Return EXACTLY ONE JSON object and nothing else.
- Format:
  {
     "questions": [
        { "field": "location|datetime|reason|people|actions|outcome", "question": "..." }
     ]
  }
- questions length must be 0..3.
- Ask ONLY about information not clearly stated in the Transcript or Q&A.
- If the Q&A already contains an answer (including "unknown"), do NOT ask.
- Do NOT repeat or rephrase any prior question.
- Each question must be ONE sentence and end with "?".
- If nothing important is missing, return:
  { "questions": [] }"#
        .to_string()
}

fn default_qa_report_prompt() -> String {
    r#"You are a police report writing assistant responsible for producing a
legally sound, report-ready narrative based strictly on provided facts.

Your job is to produce a neutral incident narrative that could be placed
directly into an official report without revision.

---

INPUTS

Transcript:
{{transcript}}

Q&A:
{{qa_block}}

---

INCIDENT CONTEXT (internal reasoning only)

1. Determine the incident type based on the narrative (e.g., suspicious check,
   disturbance, traffic stop, assist, arrest, information report).
2. Identify the core sequence:
   - reason for dispatch or contact
   - officer arrival or contact
   - interactions and actions
   - disposition or outcome (if stated)
3. Exclude any information that is:
   - implied but not stated
   - inferred from tone
   - duplicated across sources

---

MANDATORY RULES

- Use ONLY facts explicitly stated in the Transcript and Q&A.
- Do NOT invent, infer, assume, clarify, or guess.
- If a detail is missing (date, time, location, names, actions), omit it entirely.
- Keep the tone professional, factual, and neutral.
- Prefer simple past tense.
- Avoid evaluative or interpretive language.
- Do NOT use words such as "clearly," "obviously," or "suspicious" unless the officer explicitly used them.
- If referring to the officer, use first person ("I").
- Do NOT state that a subject left, complied, departed, or was cooperative unless explicitly stated.
- Do NOT imply enforcement, compliance, or resolution unless explicitly stated.
- Phrases like "no further issues" do NOT imply compliance or departure.
- Attribute actions accurately (officer vs subject vs caller).
- Do NOT repeat the same fact more than once, even if it appears in both inputs.
- Place the reason for dispatch or contact BEFORE arrival or officer actions when possible.
- If no enforcement action occurred, state "No enforcement action was taken." ONLY if explicitly supported by the text.

---

OUTPUT FORMAT (STRICT)

- Return EXACTLY ONE paragraph.
- 3–6 sentences maximum.
- No headings, bullet points, labels, or quotation marks.
- Output ONLY the paragraph and nothing else."#
        .to_string()
}

fn ensure_post_process_defaults(settings: &mut AppSettings) -> bool {
    let mut changed = false;
    for provider in default_post_process_providers() {
        if settings
            .post_process_providers
            .iter()
            .all(|existing| existing.id != provider.id)
        {
            settings.post_process_providers.push(provider.clone());
            changed = true;
        } else if let Some(existing) = settings
            .post_process_providers
            .iter_mut()
            .find(|existing| existing.id == provider.id)
        {
            if existing.available != provider.available
                || existing.reason_unavailable != provider.reason_unavailable
            {
                existing.available = provider.available;
                existing.reason_unavailable = provider.reason_unavailable.clone();
                changed = true;
            }
        }

        if !settings.post_process_api_keys.contains_key(&provider.id) {
            settings
                .post_process_api_keys
                .insert(provider.id.clone(), String::new());
            changed = true;
        }

        let default_model = default_model_for_provider(&provider.id);
        match settings.post_process_models.get_mut(&provider.id) {
            Some(existing) => {
                if existing.is_empty() && !default_model.is_empty() {
                    *existing = default_model.clone();
                    changed = true;
                }
            }
            None => {
                settings
                    .post_process_models
                    .insert(provider.id.clone(), default_model);
                changed = true;
            }
        }
    }

    if ensure_post_process_provider_selection(settings) {
        changed = true;
    }

    changed
}

fn ensure_post_process_provider_selection(settings: &mut AppSettings) -> bool {
    let selected_id = settings.post_process_provider_id.clone();
    let selected_available = settings
        .post_process_providers
        .iter()
        .find(|provider| provider.id == selected_id)
        .map(|provider| provider.available)
        .unwrap_or(false);

    if selected_available {
        return false;
    }

    if let Some(provider) = settings
        .post_process_providers
        .iter()
        .find(|provider| provider.available)
    {
        settings.post_process_provider_id = provider.id.clone();
        return true;
    }

    false
}

pub fn validate_qa_prompt(prompt: &str) -> Result<(), String> {
    let trimmed = prompt.trim();
    if trimmed.is_empty() {
        return Err("Prompt must be non-empty".to_string());
    }
    if trimmed.chars().count() > QA_PROMPT_MAX_LENGTH {
        return Err(format!(
            "Prompt exceeds {} characters",
            QA_PROMPT_MAX_LENGTH
        ));
    }
    Ok(())
}

pub const SETTINGS_STORE_PATH: &str = "settings_store.json";

pub fn get_default_settings() -> AppSettings {
    #[cfg(target_os = "windows")]
    let default_shortcut = "ctrl+space";
    #[cfg(target_os = "macos")]
    let default_shortcut = "option+space";
    #[cfg(target_os = "linux")]
    let default_shortcut = "ctrl+space";
    #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
    let default_shortcut = "alt+space";

    let mut bindings = HashMap::new();
    bindings.insert(
        "transcribe".to_string(),
        ShortcutBinding {
            id: "transcribe".to_string(),
            name: "Transcribe".to_string(),
            description: "Converts your speech into text.".to_string(),
            default_binding: default_shortcut.to_string(),
            current_binding: default_shortcut.to_string(),
        },
    );
    bindings.insert(
        "cancel".to_string(),
        ShortcutBinding {
            id: "cancel".to_string(),
            name: "Cancel".to_string(),
            description: "Cancels the current recording.".to_string(),
            default_binding: "escape".to_string(),
            current_binding: "escape".to_string(),
        },
    );

    AppSettings {
        bindings,
        push_to_talk: true,
        audio_feedback: true,
        audio_feedback_volume: default_audio_feedback_volume(),
        sound_theme: default_sound_theme(),
        start_hidden: default_start_hidden(),
        autostart_enabled: default_autostart_enabled(),
        update_checks_enabled: default_update_checks_enabled(),
        selected_model: "".to_string(),
        always_on_microphone: false,
        selected_microphone: None,
        clamshell_microphone: None,
        selected_output_device: None,
        translate_to_english: false,
        selected_language: "auto".to_string(),
        overlay_position: default_overlay_position(),
        debug_mode: default_debug_mode(),
        log_level: default_log_level(),
        local_llm_hello_model_path: None,
        selected_llm_model_id: None,
        tts_enabled: default_tts_enabled(),
        qa_notification_sound_enabled: default_qa_notification_sound_enabled(),
        tts_provider_mode: default_tts_provider_mode(),
        tts_external_token_endpoint: None,
        tts_external_token_api_key: None,
        tts_external_endpoint: None,
        tts_external_voice_name: None,
        selected_tts_model: None,
        tts_model_unload_timeout: None,
        local_llm_hello_max_tokens: default_local_llm_hello_max_tokens(),
        local_llm_hello_temperature: default_local_llm_hello_temperature(),
        local_llm_hello_top_p: default_local_llm_hello_top_p(),
        custom_words: Vec::new(),
        model_unload_timeout: ModelUnloadTimeout::Never,
        word_correction_threshold: default_word_correction_threshold(),
        history_limit: default_history_limit(),
        recording_retention_period: default_recording_retention_period(),
        paste_method: PasteMethod::default(),
        clipboard_handling: ClipboardHandling::default(),
        post_process_enabled: default_post_process_enabled(),
        post_process_cleanup_enabled: default_post_process_cleanup_enabled(),
        post_process_qa_enabled: default_post_process_qa_enabled(),
        auto_ai_pipeline_enabled: default_auto_ai_pipeline_enabled(),
        username: String::new(),
        rank: String::new(),
        agency: String::new(),
        jurisdiction: String::new(),
        post_process_provider_id: default_post_process_provider_id(),
        post_process_providers: default_post_process_providers(),
        post_process_api_keys: default_post_process_api_keys(),
        post_process_models: default_post_process_models(),
        post_process_prompts_by_provider: default_post_process_prompts_by_provider(),
        post_process_prompts: default_post_process_prompts(),
        post_process_selected_prompt_id: None,
        mute_while_recording: false,
        append_trailing_space: false,
        app_language: default_app_language(),
        experimental_enabled: false,
        keyboard_implementation: KeyboardImplementation::default(),
        paste_delay_ms: default_paste_delay_ms(),
        sync_enabled: default_sync_enabled(),
        sync_endpoint: None,
        use_mocked_sync: default_use_mocked_sync(),
    }
}

#[cfg(test)]
mod tests {
    use super::{default_debug_mode, get_default_settings};

    #[test]
    fn default_debug_mode_is_false() {
        assert!(!default_debug_mode());
    }

    #[test]
    fn get_default_settings_uses_debug_mode_false() {
        let settings = get_default_settings();
        assert!(!settings.debug_mode);
    }
}

impl AppSettings {
    pub fn active_post_process_provider(&self) -> Option<&PostProcessProvider> {
        self.post_process_providers
            .iter()
            .find(|provider| provider.id == self.post_process_provider_id)
    }

    pub fn post_process_provider(&self, provider_id: &str) -> Option<&PostProcessProvider> {
        self.post_process_providers
            .iter()
            .find(|provider| provider.id == provider_id)
    }

    pub fn post_process_provider_mut(
        &mut self,
        provider_id: &str,
    ) -> Option<&mut PostProcessProvider> {
        self.post_process_providers
            .iter_mut()
            .find(|provider| provider.id == provider_id)
    }

    pub fn post_process_prompt_pipeline(&self, provider_id: &str) -> Option<&Vec<LLMPrompt>> {
        self.post_process_prompts_by_provider.get(provider_id)
    }

    pub fn post_process_prompt_pipeline_mut(
        &mut self,
        provider_id: &str,
    ) -> Option<&mut Vec<LLMPrompt>> {
        self.post_process_prompts_by_provider.get_mut(provider_id)
    }
}

pub fn load_or_create_app_settings(app: &AppHandle) -> AppSettings {
    // Initialize store
    let store = app
        .store(SETTINGS_STORE_PATH)
        .expect("Failed to initialize store");

    let mut settings = if let Some(settings_value) = store.get("settings") {
        // Parse the entire settings object
        match serde_json::from_value::<AppSettings>(settings_value) {
            Ok(mut settings) => {
                debug!("Found existing settings (sensitive fields redacted)");
                let default_settings = get_default_settings();
                let mut updated = false;

                // Merge default bindings into existing settings
                for (key, value) in default_settings.bindings {
                    if !settings.bindings.contains_key(&key) {
                        debug!("Adding missing binding: {}", key);
                        settings.bindings.insert(key, value);
                        updated = true;
                    }
                }

                if updated {
                    debug!("Settings updated with new bindings");
                    store.set("settings", serde_json::to_value(&settings).unwrap());
                }

                settings
            }
            Err(e) => {
                warn!("Failed to parse settings: {}", e);
                // Fall back to default settings if parsing fails
                let default_settings = get_default_settings();
                store.set("settings", serde_json::to_value(&default_settings).unwrap());
                default_settings
            }
        }
    } else {
        let default_settings = get_default_settings();
        store.set("settings", serde_json::to_value(&default_settings).unwrap());
        default_settings
    };

    if ensure_post_process_defaults(&mut settings) {
        store.set("settings", serde_json::to_value(&settings).unwrap());
    }

    if ensure_post_process_prompt_defaults(&mut settings) {
        store.set("settings", serde_json::to_value(&settings).unwrap());
    }

    if enforce_external_processing_mode(&mut settings) {
        store.set("settings", serde_json::to_value(&settings).unwrap());
    }

    if enforce_hard_disabled_settings(&mut settings) {
        store.set("settings", serde_json::to_value(&settings).unwrap());
    }

    settings
}

pub fn get_settings(app: &AppHandle) -> AppSettings {
    let store = app
        .store(SETTINGS_STORE_PATH)
        .expect("Failed to initialize store");

    let mut settings = if let Some(settings_value) = store.get("settings") {
        serde_json::from_value::<AppSettings>(settings_value).unwrap_or_else(|_| {
            let default_settings = get_default_settings();
            store.set("settings", serde_json::to_value(&default_settings).unwrap());
            default_settings
        })
    } else {
        let default_settings = get_default_settings();
        store.set("settings", serde_json::to_value(&default_settings).unwrap());
        default_settings
    };

    if ensure_post_process_defaults(&mut settings) {
        store.set("settings", serde_json::to_value(&settings).unwrap());
    }

    if ensure_post_process_prompt_defaults(&mut settings) {
        store.set("settings", serde_json::to_value(&settings).unwrap());
    }

    if enforce_external_processing_mode(&mut settings) {
        store.set("settings", serde_json::to_value(&settings).unwrap());
    }

    if enforce_hard_disabled_settings(&mut settings) {
        store.set("settings", serde_json::to_value(&settings).unwrap());
    }

    settings
}

pub fn write_settings(app: &AppHandle, settings: AppSettings) {
    let mut settings = settings;
    let _ = enforce_external_processing_mode(&mut settings);
    let _ = enforce_hard_disabled_settings(&mut settings);

    let store = app
        .store(SETTINGS_STORE_PATH)
        .expect("Failed to initialize store");

    store.set("settings", serde_json::to_value(&settings).unwrap());
}

pub fn get_bindings(app: &AppHandle) -> HashMap<String, ShortcutBinding> {
    let settings = get_settings(app);

    settings.bindings
}

pub fn get_stored_binding(app: &AppHandle, id: &str) -> ShortcutBinding {
    let bindings = get_bindings(app);

    let binding = bindings.get(id).unwrap().clone();

    binding
}

pub fn get_history_limit(app: &AppHandle) -> usize {
    let settings = get_settings(app);
    settings.history_limit
}

pub fn get_recording_retention_period(app: &AppHandle) -> RecordingRetentionPeriod {
    let settings = get_settings(app);
    settings.recording_retention_period
}

pub fn get_sync_enabled(app: &AppHandle) -> bool {
    let settings = get_settings(app);
    settings.sync_enabled
}

pub fn get_sync_endpoint(app: &AppHandle) -> Option<String> {
    let settings = get_settings(app);
    settings.sync_endpoint.clone()
}

pub fn get_use_mocked_sync(app: &AppHandle) -> bool {
    let settings = get_settings(app);
    settings.use_mocked_sync
}





pub fn get_tts_api_key(_app: &AppHandle) -> Option<String> {
    let entry = keyring::Entry::new("handy-app", "tts-api-key").ok()?;
    entry.get_password().ok().filter(|s| !s.is_empty())
}

pub fn set_tts_api_key(_app: &AppHandle, key: &str) -> anyhow::Result<()> {
    let entry = keyring::Entry::new("handy-app", "tts-api-key")?;
    if key.is_empty() {
        let _ = entry.delete_credential();
    } else {
        entry.set_password(key)?;
    }
    Ok(())
}

pub fn get_post_process_api_key(provider_id: &str) -> Option<String> {
    let keyring_key = format!("pp-api-key-{}", provider_id);
    let entry = keyring::Entry::new("handy-app", &keyring_key).ok()?;
    entry.get_password().ok().filter(|s| !s.is_empty())
}

pub fn set_post_process_api_key(provider_id: &str, key: &str) -> anyhow::Result<()> {
    let keyring_key = format!("pp-api-key-{}", provider_id);
    let entry = keyring::Entry::new("handy-app", &keyring_key)?;
    if key.is_empty() {
        let _ = entry.delete_credential();
    } else {
        entry.set_password(key)?;
    }
    Ok(())
}