use crate::settings::{get_settings, write_settings};
use anyhow::Result;
use futures_util::StreamExt;
use log::{debug, info, warn};
use serde::{Deserialize, Serialize};
use specta::Type;
use std::collections::HashMap;
use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::sync::Mutex;
use tauri::{AppHandle, Emitter, Manager};

const DEFAULT_LLM_MODEL_ID: &str = "llama-3.2-3b-instruct-q5_k_m";

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct LlmModelInfo {
    pub id: String,
    pub name: String,
    pub filename: String,
    pub url: Option<String>,
    pub size_mb: u64,
    pub is_downloaded: bool,
    pub is_downloading: bool,
    pub partial_size: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct LlmDownloadProgress {
    pub model_id: String,
    pub downloaded: u64,
    pub total: u64,
    pub percentage: f64,
}

pub struct LlmModelManager {
    app_handle: AppHandle,
    models_dir: PathBuf,
    available_models: Mutex<HashMap<String, LlmModelInfo>>,
}

impl LlmModelManager {
    pub fn new(app_handle: &AppHandle) -> Result<Self> {
        let models_dir = app_handle
            .path()
            .app_data_dir()
            .map_err(|e| anyhow::anyhow!("Failed to get app data dir: {}", e))?
            .join("llm_models");

        if !models_dir.exists() {
            fs::create_dir_all(&models_dir)?;
        }

        let mut available_models = HashMap::new();

        available_models.insert(
            "meta-llama-3.1-8b-instruct-q5_k_m".to_string(),
            LlmModelInfo {
                id: "meta-llama-3.1-8b-instruct-q5_k_m".to_string(),
                name: "Meta-Llama-3.1-8B-Instruct-Q5_K_M".to_string(),
                filename: "Meta-Llama-3.1-8B-Instruct.Q5_K_M.gguf".to_string(),
                url: Some(
                    "https://huggingface.co/QuantFactory/Meta-Llama-3.1-8B-Instruct-GGUF/resolve/main/Meta-Llama-3.1-8B-Instruct.Q5_K_M.gguf"
                        .to_string(),
                ),
                size_mb: 0,
                is_downloaded: false,
                is_downloading: false,
                partial_size: 0,
            },
        );

        available_models.insert(
            "llama-3.2-3b-instruct-q5_k_m".to_string(),
            LlmModelInfo {
                id: "llama-3.2-3b-instruct-q5_k_m".to_string(),
                name: "Llama-3.2-3B-Instruct-Q5_K_M".to_string(),
                filename: "Llama-3.2-3B-Instruct.Q5_K_M.gguf".to_string(),
                url: Some(
                    "https://huggingface.co/QuantFactory/Llama-3.2-3B-Instruct-GGUF/resolve/main/Llama-3.2-3B-Instruct.Q5_K_M.gguf"
                        .to_string(),
                ),
                size_mb: 0,
                is_downloaded: false,
                is_downloading: false,
                partial_size: 0,
            },
        );

        let manager = Self {
            app_handle: app_handle.clone(),
            models_dir,
            available_models: Mutex::new(available_models),
        };

        manager.update_download_status()?;
        manager.auto_select_model_if_needed()?;

        Ok(manager)
    }

    pub fn get_available_models(&self) -> Vec<LlmModelInfo> {
        let models = self.available_models.lock().unwrap();
        models.values().cloned().collect()
    }

    pub fn get_model_info(&self, model_id: &str) -> Option<LlmModelInfo> {
        let models = self.available_models.lock().unwrap();
        models.get(model_id).cloned()
    }

    pub fn is_model_ready(&self, model_id: &str) -> bool {
        let Some(model) = self.get_model_info(model_id) else {
            return false;
        };

        self.models_dir.join(&model.filename).is_file()
    }

    fn update_download_status(&self) -> Result<()> {
        let mut models = self.available_models.lock().unwrap();

        for model in models.values_mut() {
            let model_path = self.models_dir.join(&model.filename);
            let partial_path = self
                .models_dir
                .join(format!("{}.partial", &model.filename));

            model.is_downloaded = model_path.exists();
            model.is_downloading = false;

            model.partial_size = if partial_path.exists() {
                partial_path.metadata().map(|m| m.len()).unwrap_or(0)
            } else {
                0
            };
        }

        Ok(())
    }

    fn auto_select_model_if_needed(&self) -> Result<()> {
        let settings = get_settings(&self.app_handle);
        let selected = settings.selected_llm_model_id.clone();

        let needs_selection = match selected {
            Some(ref id) if !id.trim().is_empty() => {
                let models = self.available_models.lock().unwrap();
                let candidate = models.get(id);
                candidate.map(|model| !model.is_downloaded).unwrap_or(true)
            }
            _ => true,
        };

        if needs_selection {
            let models = self.available_models.lock().unwrap();
            if let Some(available_model) = models.values().find(|model| model.is_downloaded) {
                info!(
                    "Auto-selecting LLM model: {} ({})",
                    available_model.id, available_model.name
                );

                let mut updated_settings = settings;
                updated_settings.selected_llm_model_id = Some(available_model.id.clone());
                write_settings(&self.app_handle, updated_settings);
            }
        }

        Ok(())
    }

    pub fn get_selected_model_id(&self) -> Option<String> {
        let settings = get_settings(&self.app_handle);
        settings.selected_llm_model_id
    }

    pub fn set_selected_model_id(&self, model_id: &str) -> Result<()> {
        let mut settings = get_settings(&self.app_handle);
        settings.selected_llm_model_id = Some(model_id.to_string());
        write_settings(&self.app_handle, settings);
        Ok(())
    }

    pub fn default_model_id(&self) -> &str {
        DEFAULT_LLM_MODEL_ID
    }

    pub async fn resolve_active_model_path(&self) -> Result<PathBuf> {
        if let Some(selected_id) = self.get_selected_model_id() {
            if let Ok(path) = self.get_model_path(&selected_id) {
                return Ok(path);
            }
        }

        let available_models = self.get_available_models();
        if let Some(downloaded) = available_models.iter().find(|model| model.is_downloaded) {
            self.set_selected_model_id(&downloaded.id)?;
            let _ = self
                .app_handle
                .emit("llm-model-selection-changed", downloaded.id.clone());
            return self.get_model_path(&downloaded.id);
        }

        let default_id = self.default_model_id().to_string();
        info!(
            "No LLM models available. Auto-downloading default model: {}",
            default_id
        );
        self.download_model(&default_id).await?;
        self.set_selected_model_id(&default_id)?;
        let _ = self
            .app_handle
            .emit("llm-model-selection-changed", default_id.clone());
        self.get_model_path(&default_id)
    }

    pub async fn download_model(&self, model_id: &str) -> Result<()> {
        let model_info = {
            let models = self.available_models.lock().unwrap();
            models.get(model_id).cloned()
        };

        let model_info =
            model_info.ok_or_else(|| anyhow::anyhow!("Model not found: {}", model_id))?;

        let url = model_info
            .url
            .ok_or_else(|| anyhow::anyhow!("No download URL for model"))?;
        let model_path = self.models_dir.join(&model_info.filename);
        let partial_path = self
            .models_dir
            .join(format!("{}.partial", &model_info.filename));

        if model_path.exists() {
            if partial_path.exists() {
                let _ = fs::remove_file(&partial_path);
            }
            self.update_download_status()?;
            return Ok(());
        }

        let mut resume_from = if partial_path.exists() {
            let size = partial_path.metadata()?.len();
            info!("Resuming LLM download {} from byte {}", model_id, size);
            size
        } else {
            info!("Starting LLM download {} from {}", model_id, url);
            0
        };

        {
            let mut models = self.available_models.lock().unwrap();
            if let Some(model) = models.get_mut(model_id) {
                model.is_downloading = true;
            }
        }

        let start_progress = LlmDownloadProgress {
            model_id: model_id.to_string(),
            downloaded: resume_from,
            total: 0,
            percentage: 0.0,
        };
        let _ = self
            .app_handle
            .emit("llm-model-download-progress", &start_progress);

        let client = reqwest::Client::new();
        let mut request = client.get(&url).header("User-Agent", "handy-app");

        if resume_from > 0 {
            request = request.header("Range", format!("bytes={}-", resume_from));
        }

        let mut response = request.send().await?;
        info!(
            "LLM download response {} (content-length: {:?}) for {}",
            response.status(),
            response.content_length(),
            model_id
        );

        if resume_from > 0 && response.status() == reqwest::StatusCode::OK {
            warn!(
                "Server does not support range requests for {}, restarting",
                model_id
            );
            drop(response);
            let _ = fs::remove_file(&partial_path);
            resume_from = 0;
            response = client
                .get(&url)
                .header("User-Agent", "handy-app")
                .send()
                .await?;
            info!(
                "LLM download restart response {} (content-length: {:?}) for {}",
                response.status(),
                response.content_length(),
                model_id
            );
        }

        if !response.status().is_success()
            && response.status() != reqwest::StatusCode::PARTIAL_CONTENT
        {
            {
                let mut models = self.available_models.lock().unwrap();
                if let Some(model) = models.get_mut(model_id) {
                    model.is_downloading = false;
                }
            }
            return Err(anyhow::anyhow!(
                "Failed to download LLM model: HTTP {}",
                response.status()
            ));
        }

        let total_size = if resume_from > 0 {
            resume_from + response.content_length().unwrap_or(0)
        } else {
            response.content_length().unwrap_or(0)
        };

        let mut downloaded = resume_from;
        let mut stream = response.bytes_stream();

        let mut file = if resume_from > 0 {
            std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(&partial_path)?
        } else {
            std::fs::File::create(&partial_path)?
        };

        let initial_progress = LlmDownloadProgress {
            model_id: model_id.to_string(),
            downloaded,
            total: total_size,
            percentage: if total_size > 0 {
                (downloaded as f64 / total_size as f64) * 100.0
            } else {
                0.0
            },
        };
        let _ = self
            .app_handle
            .emit("llm-model-download-progress", &initial_progress);

        while let Some(chunk) = stream.next().await {
            let chunk = chunk.map_err(|e| {
                {
                    let mut models = self.available_models.lock().unwrap();
                    if let Some(model) = models.get_mut(model_id) {
                        model.is_downloading = false;
                    }
                }
                e
            })?;

            file.write_all(&chunk)?;
            downloaded += chunk.len() as u64;

            let percentage = if total_size > 0 {
                (downloaded as f64 / total_size as f64) * 100.0
            } else {
                0.0
            };

            let progress = LlmDownloadProgress {
                model_id: model_id.to_string(),
                downloaded,
                total: total_size,
                percentage,
            };

            let _ = self.app_handle.emit("llm-model-download-progress", &progress);
        }

        file.flush()?;
        drop(file);

        if total_size > 0 {
            let actual_size = partial_path.metadata()?.len();
            if actual_size != total_size {
                let _ = fs::remove_file(&partial_path);
                {
                    let mut models = self.available_models.lock().unwrap();
                    if let Some(model) = models.get_mut(model_id) {
                        model.is_downloading = false;
                    }
                }
                return Err(anyhow::anyhow!(
                    "Download incomplete: expected {} bytes, got {} bytes",
                    total_size,
                    actual_size
                ));
            }
        }

        fs::rename(&partial_path, &model_path)?;

        {
            let mut models = self.available_models.lock().unwrap();
            if let Some(model) = models.get_mut(model_id) {
                model.is_downloading = false;
                model.is_downloaded = true;
                model.partial_size = 0;
            }
        }

        let _ = self
            .app_handle
            .emit("llm-model-download-complete", model_id);

        info!("Successfully downloaded LLM model {}", model_id);
        Ok(())
    }

    pub fn delete_model(&self, model_id: &str) -> Result<()> {
        debug!("LlmModelManager: delete_model called for: {}", model_id);

        let model_info = {
            let models = self.available_models.lock().unwrap();
            models.get(model_id).cloned()
        };

        let model_info =
            model_info.ok_or_else(|| anyhow::anyhow!("Model not found: {}", model_id))?;

        let model_path = self.models_dir.join(&model_info.filename);
        let partial_path = self
            .models_dir
            .join(format!("{}.partial", &model_info.filename));

        let mut deleted_something = false;

        if model_path.exists() {
            fs::remove_file(&model_path)?;
            deleted_something = true;
        }

        if partial_path.exists() {
            fs::remove_file(&partial_path)?;
            deleted_something = true;
        }

        if !deleted_something {
            return Err(anyhow::anyhow!("No model files found to delete"));
        }

        self.update_download_status()?;

        let selected_id = self.get_selected_model_id();
        if selected_id.as_deref() == Some(model_id) {
            let models = self.available_models.lock().unwrap();
            let fallback_id = models
                .values()
                .find(|model| model.is_downloaded)
                .map(|model| model.id.clone());
            drop(models);

            if let Some(fallback_id) = fallback_id {
                self.set_selected_model_id(&fallback_id)?;
                let _ = self
                    .app_handle
                    .emit("llm-model-selection-changed", fallback_id);
            } else {
                let mut settings = get_settings(&self.app_handle);
                settings.selected_llm_model_id = None;
                write_settings(&self.app_handle, settings);
            }
        }
        Ok(())
    }

    pub fn get_model_path(&self, model_id: &str) -> Result<PathBuf> {
        let model_info = self
            .get_model_info(model_id)
            .ok_or_else(|| anyhow::anyhow!("Model not found: {}", model_id))?;

        if !model_info.is_downloaded {
            return Err(anyhow::anyhow!("Model not available: {}", model_id));
        }

        if model_info.is_downloading {
            return Err(anyhow::anyhow!(
                "Model is currently downloading: {}",
                model_id
            ));
        }

        let model_path = self.models_dir.join(&model_info.filename);
        let partial_path = self
            .models_dir
            .join(format!("{}.partial", &model_info.filename));

        if model_path.exists() && !partial_path.exists() {
            Ok(model_path)
        } else {
            Err(anyhow::anyhow!(
                "Complete model file not found: {}",
                model_id
            ))
        }
    }
}
