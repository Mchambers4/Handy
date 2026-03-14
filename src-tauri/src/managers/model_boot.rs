use crate::managers::llm_models::LlmModelManager;
use crate::managers::model::ModelManager;
use crate::managers::model_boot_defaults::default_provisioning_manifest;
use crate::managers::model_boot_registry::ModelBootRegistry;
use crate::managers::model_boot_types::{
    BootPhase, BootStatus, CategoryInstallRecord, CategoryLifecycleStatus, CategoryState,
    ModelCategory, ProvisioningState, StartProvisioningResponse,
};
use crate::managers::model_bundle::{InstallModelBundleRequest, ModelBundleManager};
use crate::managers::tts::TtsManager;
use crate::settings::{get_settings, write_settings, AppSettings};
use anyhow::Result;
use std::fs;
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Emitter, Manager};
use uuid::Uuid;

pub struct ModelBootManager {
    app_handle: AppHandle,
    model_manager: Arc<ModelManager>,
    model_bundle_manager: Arc<ModelBundleManager>,
    llm_model_manager: Arc<LlmModelManager>,
    tts_manager: Arc<TtsManager>,
    registry: ModelBootRegistry,
    active_state: Arc<Mutex<Option<ProvisioningState>>>,
    runtime_missing_emitted: Mutex<bool>,
    seeded_hydration_attempted: Mutex<bool>,
}

fn is_category_required(category: &ModelCategory) -> bool {
    match category {
        ModelCategory::Stt => true,
        // External-only processing does not require local LLM/TTS bundles.
        ModelCategory::Llm | ModelCategory::Tts => false,
    }
}

pub(crate) fn requires_provisioning(categories: &[CategoryState]) -> bool {
    categories
        .iter()
        .any(|category| {
            is_category_required(&category.category)
                && category.status != CategoryLifecycleStatus::Ready
        })
}

pub(crate) fn categories_to_provision(categories: &[CategoryState]) -> Vec<ModelCategory> {
    categories
        .iter()
        .filter(|category| {
            is_category_required(&category.category)
                && category.status != CategoryLifecycleStatus::Ready
        })
        .map(|category| category.category.clone())
        .collect()
}

pub(crate) fn failed_categories(categories: &[CategoryState]) -> Vec<ModelCategory> {
    categories
        .iter()
        .filter(|category| {
            is_category_required(&category.category)
                && category.status == CategoryLifecycleStatus::Failed
        })
        .map(|category| category.category.clone())
        .collect()
}

pub(crate) fn status_from_probe(is_ready: bool) -> CategoryLifecycleStatus {
    if is_ready {
        CategoryLifecycleStatus::Ready
    } else {
        CategoryLifecycleStatus::Queued
    }
}

fn category_version(category: &ModelCategory) -> String {
    default_provisioning_manifest()
        .categories
        .iter()
        .find(|entry| &entry.category == category)
        .map(|entry| entry.version.clone())
        .unwrap_or_else(|| "unknown".to_string())
}

fn category_install_path(app_handle: &AppHandle, category: &ModelCategory) -> Option<String> {
    let manifest = default_provisioning_manifest();
    let entry = manifest
        .categories
        .iter()
        .find(|manifest_entry| &manifest_entry.category == category)?;

    let app_data = app_handle.path().app_data_dir().ok()?;
    Some(
        app_data
            .join(&entry.install_subdir)
            .join(&entry.entrypoint)
            .to_string_lossy()
            .to_string(),
    )
}

fn format_category_error(category: &ModelCategory, err: &str) -> String {
    let category_label = match category {
        ModelCategory::Stt => "STT",
        ModelCategory::Llm => "LLM",
        ModelCategory::Tts => "TTS",
    };

    format!("{} provisioning failed: {}", category_label, err)
}

pub(crate) fn apply_default_model_selections_if_missing(
    settings: &mut AppSettings,
    default_stt_model_id: &str,
    default_llm_model_id: &str,
    default_tts_model_id: &str,
) -> bool {
    let mut changed = false;

    if settings.selected_model.trim().is_empty() {
        settings.selected_model = default_stt_model_id.to_string();
        changed = true;
    }

    let llm_missing = settings
        .selected_llm_model_id
        .as_ref()
        .map(|id| id.trim().is_empty())
        .unwrap_or(true);
    if llm_missing {
        settings.selected_llm_model_id = Some(default_llm_model_id.to_string());
        changed = true;
    }

    let tts_missing = settings
        .selected_tts_model
        .as_ref()
        .map(|id| id.trim().is_empty())
        .unwrap_or(true);
    if tts_missing {
        settings.selected_tts_model = Some(default_tts_model_id.to_string());
        changed = true;
    }

    changed
}

impl ModelBootManager {
    pub fn new(
        app_handle: &AppHandle,
        model_manager: Arc<ModelManager>,
        model_bundle_manager: Arc<ModelBundleManager>,
        llm_model_manager: Arc<LlmModelManager>,
        tts_manager: Arc<TtsManager>,
    ) -> Result<Self> {
        let registry_path = app_handle
            .path()
            .app_data_dir()
            .map_err(|e| anyhow::anyhow!("Failed to get app data dir: {}", e))?
            .join("models")
            .join("installed.json");

        Ok(Self {
            app_handle: app_handle.clone(),
            model_manager,
            model_bundle_manager,
            llm_model_manager,
            tts_manager,
            registry: ModelBootRegistry::new(registry_path),
            active_state: Arc::new(Mutex::new(None)),
            runtime_missing_emitted: Mutex::new(false),
            seeded_hydration_attempted: Mutex::new(false),
        })
    }

    fn hydrate_seeded_bundle_if_present(&self) {
        {
            let mut attempted = self.seeded_hydration_attempted.lock().unwrap();
            if *attempted {
                return;
            }
            *attempted = true;
        }

        let Ok(app_data_dir) = self.app_handle.path().app_data_dir() else {
            return;
        };

        let seeded_zip_path = app_data_dir.join("downloads").join("models.zip");
        if !seeded_zip_path.exists() {
            return;
        }

        log::info!(
            "model_boot seeded archive detected at {}",
            seeded_zip_path.to_string_lossy()
        );

        if let Err(error) =
            ModelBundleManager::extract_bundle_zip(&seeded_zip_path, &app_data_dir, None, None)
        {
            log::warn!("model_boot seeded archive extraction failed: {}", error);
            let _ = fs::remove_file(&seeded_zip_path);
            return;
        }

        match ModelBundleManager::validate_installed_folders(&app_data_dir) {
            Ok(_) => {
                if let Err(error) = fs::remove_file(&seeded_zip_path) {
                    if error.kind() != std::io::ErrorKind::NotFound {
                        log::warn!("model_boot seeded archive cleanup failed: {}", error);
                    }
                }
            }
            Err(error) => {
                log::warn!("model_boot seeded archive validation failed: {}", error);
                if let Err(remove_err) = fs::remove_file(&seeded_zip_path) {
                    if remove_err.kind() != std::io::ErrorKind::NotFound {
                        log::warn!("model_boot seeded archive cleanup failed: {}", remove_err);
                    }
                }
            }
        }
    }

    fn emit_runtime_missing_if_needed(&self, categories: &[CategoryState]) {
        let has_repair_needed = categories
            .iter()
            .any(|category| category.error_message.is_some());

        if !has_repair_needed {
            *self.runtime_missing_emitted.lock().unwrap() = false;
            return;
        }

        let mut emitted = self.runtime_missing_emitted.lock().unwrap();
        if *emitted {
            return;
        }

        let missing_categories: Vec<ModelCategory> = categories
            .iter()
            .filter(|category| category.error_message.is_some())
            .map(|category| category.category.clone())
            .collect();

        let payload = serde_json::json!({
            "message": "A required local model became unavailable. Restart to repair setup.",
            "missingCategories": missing_categories,
        });

        let _ = self
            .app_handle
            .emit("model-provisioning-runtime-missing", payload);
        *emitted = true;
    }

    fn promote_category_install_marker(
        app_handle: &AppHandle,
        category: &ModelCategory,
    ) -> Result<()> {
        let model_dir = app_handle
            .path()
            .app_data_dir()
            .map_err(|e| anyhow::anyhow!("Failed to get app data dir: {}", e))?
            .join("models")
            .join("provisioning");
        fs::create_dir_all(&model_dir)?;

        let category_name = match category {
            ModelCategory::Stt => "stt",
            ModelCategory::Llm => "llm",
            ModelCategory::Tts => "tts",
        };

        let tmp_path = model_dir.join(format!("{}.tmp", category_name));
        let ready_path = model_dir.join(format!("{}.ready", category_name));
        fs::write(&tmp_path, chrono::Utc::now().to_rfc3339())?;

        if ready_path.exists() {
            fs::remove_file(&ready_path)?;
        }
        fs::rename(tmp_path, ready_path)?;

        Ok(())
    }

    fn persist_and_emit_state(
        app_handle: &AppHandle,
        active_state: &Arc<Mutex<Option<ProvisioningState>>>,
        state: ProvisioningState,
    ) {
        *active_state.lock().unwrap() = Some(state.clone());
        let _ = app_handle.emit("model-provisioning-state-changed", &state);
    }

    fn category_default_ids(&self) -> (String, String, String) {
        let manifest = default_provisioning_manifest();
        let stt = manifest
            .categories
            .iter()
            .find(|entry| entry.category == ModelCategory::Stt)
            .map(|entry| entry.model_id.clone())
            .unwrap_or_else(|| "parakeet-tdt-0.6b-v3".to_string());
        let llm = manifest
            .categories
            .iter()
            .find(|entry| entry.category == ModelCategory::Llm)
            .map(|entry| entry.model_id.clone())
            .unwrap_or_else(|| "llama-3.2-3b-instruct-q5_k_m".to_string());
        let tts = manifest
            .categories
            .iter()
            .find(|entry| entry.category == ModelCategory::Tts)
            .map(|entry| entry.model_id.clone())
            .unwrap_or_else(|| "piper-en-us-joe-medium".to_string());
        (stt, llm, tts)
    }

    fn ensure_default_model_selections_if_missing(
        app_handle: &AppHandle,
        default_stt_model_id: &str,
        default_llm_model_id: &str,
        default_tts_model_id: &str,
    ) {
        let mut settings = get_settings(app_handle);
        if apply_default_model_selections_if_missing(
            &mut settings,
            default_stt_model_id,
            default_llm_model_id,
            default_tts_model_id,
        ) {
            write_settings(app_handle, settings);
        }
    }

    fn build_category_states(&self) -> Vec<CategoryState> {
        let (stt_id, llm_id, tts_id) = self.category_default_ids();
        let registry = self.registry.load().unwrap_or_default();

        let llm_required = is_category_required(&ModelCategory::Llm);
        let tts_required = is_category_required(&ModelCategory::Tts);

        let stt_ready = self.model_manager.is_model_ready(&stt_id);
        let llm_ready = if llm_required {
            self.llm_model_manager.is_model_ready(&llm_id)
        } else {
            true
        };
        let tts_ready = if tts_required {
            self.tts_manager.is_model_ready(&tts_id)
        } else {
            true
        };

        let stt_error = if !stt_ready && registry.records.contains_key(&ModelCategory::Stt) {
            Some("Installed STT artifact is missing or invalid and will be repaired".to_string())
        } else {
            None
        };
        let llm_error = if llm_required
            && !llm_ready
            && registry.records.contains_key(&ModelCategory::Llm)
        {
            Some("Installed LLM artifact is missing or invalid and will be repaired".to_string())
        } else {
            None
        };
        let tts_error = if tts_required
            && !tts_ready
            && registry.records.contains_key(&ModelCategory::Tts)
        {
            Some("Installed TTS artifact is missing or invalid and will be repaired".to_string())
        } else {
            None
        };

        vec![
            CategoryState {
                category: ModelCategory::Stt,
                status: status_from_probe(stt_ready),
                progress_percent: None,
                downloaded_bytes: None,
                total_bytes: None,
                error_message: stt_error,
            },
            CategoryState {
                category: ModelCategory::Tts,
                status: status_from_probe(tts_ready),
                progress_percent: None,
                downloaded_bytes: None,
                total_bytes: None,
                error_message: tts_error,
            },
            CategoryState {
                category: ModelCategory::Llm,
                status: status_from_probe(llm_ready),
                progress_percent: None,
                downloaded_bytes: None,
                total_bytes: None,
                error_message: llm_error,
            },
        ]
    }

    pub fn model_boot_status(&self) -> Result<BootStatus> {
        if let Some(active) = self.active_state.lock().unwrap().clone() {
            let requires_provisioning = requires_provisioning(&active.categories);
            return Ok(BootStatus {
                requires_provisioning,
                boot_phase: active.boot_phase,
                categories: active.categories,
                active_session_id: Some(active.session_id),
            });
        }

        self.hydrate_seeded_bundle_if_present();

        let categories = self.build_category_states();
        self.emit_runtime_missing_if_needed(&categories);
        let requires_provisioning = requires_provisioning(&categories);

        if !requires_provisioning {
            let (stt_id, llm_id, tts_id) = self.category_default_ids();
            Self::ensure_default_model_selections_if_missing(
                &self.app_handle,
                &stt_id,
                &llm_id,
                &tts_id,
            );
        }

        Ok(BootStatus {
            requires_provisioning,
            boot_phase: if requires_provisioning {
                BootPhase::Checking
            } else {
                BootPhase::Ready
            },
            categories,
            active_session_id: None,
        })
    }

    pub fn start_model_provisioning(&self) -> Result<StartProvisioningResponse> {
        if let Some(state) = self.active_state.lock().unwrap().clone() {
            if state.boot_phase == BootPhase::Provisioning {
                return Ok(StartProvisioningResponse {
                    accepted: true,
                    session_id: Some(state.session_id),
                    message: Some("Provisioning is already in progress".to_string()),
                });
            }
        }

        let status = self.model_boot_status()?;
        if !status.requires_provisioning {
            return Ok(StartProvisioningResponse {
                accepted: false,
                session_id: None,
                message: Some("All required categories are already ready".to_string()),
            });
        }

        let session_id = Uuid::new_v4().to_string();
        let initial_state = ProvisioningState {
            session_id: session_id.clone(),
            boot_phase: BootPhase::Provisioning,
            categories: status.categories,
            can_retry: false,
        };

        Self::persist_and_emit_state(&self.app_handle, &self.active_state, initial_state.clone());

        let app_handle = self.app_handle.clone();
        let active_state = self.active_state.clone();
        let registry = self.registry.clone();
        let model_manager = self.model_manager.clone();
        let model_bundle_manager = self.model_bundle_manager.clone();
        let llm_model_manager = self.llm_model_manager.clone();
        let tts_manager = self.tts_manager.clone();
        let (stt_id, llm_id, tts_id) = self.category_default_ids();

        tauri::async_runtime::spawn(async move {
            let mut state = initial_state;

            let to_provision = categories_to_provision(&state.categories);

            let mut update_category =
                |category: &ModelCategory,
                 status: CategoryLifecycleStatus,
                 error_message: Option<String>| {
                    if let Some(entry) = state
                        .categories
                        .iter_mut()
                        .find(|entry| &entry.category == category)
                    {
                        entry.status = status;
                        entry.error_message = error_message;
                    }
                    Self::persist_and_emit_state(&app_handle, &active_state, state.clone());
                };

            for category in to_provision {
                update_category(&category, CategoryLifecycleStatus::Downloading, None);

                let category_result = match category {
                    ModelCategory::Stt => {
                        let settings = get_settings(&app_handle);
                        let api_key = settings
                            .tts_external_token_api_key
                            .as_deref()
                            .map(str::trim)
                            .filter(|value| !value.is_empty())
                            .ok_or_else(|| anyhow::anyhow!("Missing Blue Partner Key"));

                        match api_key {
                            Ok(api_key) => model_bundle_manager
                                .install_model_bundle(InstallModelBundleRequest {
                                    api_key: api_key.to_string(),
                                    version: "v1".to_string(),
                                    package_filename: None,
                                })
                                .await
                                .map(|_| {
                                    if !model_manager.is_model_ready(&stt_id) {
                                        Err(anyhow::anyhow!(
                                            "STT model verification failed after model bundle install"
                                        ))
                                    } else {
                                        Ok(())
                                    }
                                }),
                            Err(error) => Err(error),
                        }
                    }
                    ModelCategory::Llm => {
                        llm_model_manager.download_model(&llm_id).await.map(|_| {
                            if !llm_model_manager.is_model_ready(&llm_id) {
                                Err(anyhow::anyhow!("LLM model verification failed"))
                            } else {
                                Ok(())
                            }
                        })
                    }
                    ModelCategory::Tts => tts_manager.download_model(&tts_id).await.map(|_| {
                        if !tts_manager.is_model_ready(&tts_id) {
                            Err(anyhow::anyhow!("TTS model verification failed"))
                        } else {
                            Ok(())
                        }
                    }),
                };

                match category_result {
                    Ok(Ok(())) => {
                        update_category(&category, CategoryLifecycleStatus::Installing, None);

                        if let Err(err) =
                            Self::promote_category_install_marker(&app_handle, &category)
                        {
                            update_category(
                                &category,
                                CategoryLifecycleStatus::Failed,
                                Some(err.to_string()),
                            );
                            continue;
                        }

                        update_category(&category, CategoryLifecycleStatus::Verifying, None);
                        update_category(&category, CategoryLifecycleStatus::Ready, None);

                        if let Some(install_path) = category_install_path(&app_handle, &category) {
                            let record = CategoryInstallRecord {
                                category: category.clone(),
                                installed_model_id: match category {
                                    ModelCategory::Stt => stt_id.clone(),
                                    ModelCategory::Llm => llm_id.clone(),
                                    ModelCategory::Tts => tts_id.clone(),
                                },
                                installed_version: category_version(&category),
                                install_path,
                                installed_at: chrono::Utc::now().to_rfc3339(),
                                verified_at: Some(chrono::Utc::now().to_rfc3339()),
                                sha256_verified: false,
                                probe_verified: true,
                                last_error: None,
                            };
                            let _ = registry.update_record(record);
                        }
                    }
                    Ok(Err(err)) | Err(err) => {
                        update_category(
                            &category,
                            CategoryLifecycleStatus::Failed,
                            Some(format_category_error(&category, &err.to_string())),
                        );
                    }
                }
            }

            let all_ready = state
                .categories
                .iter()
                .all(|category| category.status == CategoryLifecycleStatus::Ready);
            state.boot_phase = if all_ready {
                BootPhase::Ready
            } else {
                BootPhase::Error
            };
            state.can_retry = !all_ready;

            if all_ready {
                Self::ensure_default_model_selections_if_missing(
                    &app_handle,
                    &stt_id,
                    &llm_id,
                    &tts_id,
                );
            }

            Self::persist_and_emit_state(&app_handle, &active_state, state);
        });

        Ok(StartProvisioningResponse {
            accepted: true,
            session_id: Some(session_id),
            message: Some("Provisioning session started".to_string()),
        })
    }

    pub fn retry_failed_model_provisioning(&self) -> Result<StartProvisioningResponse> {
        let Some(current_state) = self.active_state.lock().unwrap().clone() else {
            return self.start_model_provisioning();
        };

        let to_retry = failed_categories(&current_state.categories);
        if to_retry.is_empty() {
            return Ok(StartProvisioningResponse {
                accepted: false,
                session_id: Some(current_state.session_id),
                message: Some("No failed categories to retry".to_string()),
            });
        }

        let session_id = Uuid::new_v4().to_string();
        let mut categories = current_state.categories.clone();
        for category in categories.iter_mut() {
            if category.status == CategoryLifecycleStatus::Failed {
                category.status = CategoryLifecycleStatus::Queued;
                category.error_message = None;
            }
        }

        let initial_state = ProvisioningState {
            session_id: session_id.clone(),
            boot_phase: BootPhase::Provisioning,
            categories,
            can_retry: false,
        };

        Self::persist_and_emit_state(&self.app_handle, &self.active_state, initial_state.clone());

        let app_handle = self.app_handle.clone();
        let active_state = self.active_state.clone();
        let registry = self.registry.clone();
        let model_manager = self.model_manager.clone();
        let model_bundle_manager = self.model_bundle_manager.clone();
        let llm_model_manager = self.llm_model_manager.clone();
        let tts_manager = self.tts_manager.clone();
        let (stt_id, llm_id, tts_id) = self.category_default_ids();

        tauri::async_runtime::spawn(async move {
            let mut state = initial_state;

            let mut update_category =
                |category: &ModelCategory,
                 status: CategoryLifecycleStatus,
                 error_message: Option<String>| {
                    if let Some(entry) = state
                        .categories
                        .iter_mut()
                        .find(|entry| &entry.category == category)
                    {
                        entry.status = status;
                        entry.error_message = error_message;
                    }
                    Self::persist_and_emit_state(&app_handle, &active_state, state.clone());
                };

            for category in to_retry {
                update_category(&category, CategoryLifecycleStatus::Downloading, None);

                let category_result = match category {
                    ModelCategory::Stt => {
                        let settings = get_settings(&app_handle);
                        let api_key = settings
                            .tts_external_token_api_key
                            .as_deref()
                            .map(str::trim)
                            .filter(|value| !value.is_empty())
                            .ok_or_else(|| anyhow::anyhow!("Missing Blue Partner Key"));

                        match api_key {
                            Ok(api_key) => model_bundle_manager
                                .install_model_bundle(InstallModelBundleRequest {
                                    api_key: api_key.to_string(),
                                    version: "v1".to_string(),
                                    package_filename: None,
                                })
                                .await
                                .map(|_| {
                                    if !model_manager.is_model_ready(&stt_id) {
                                        Err(anyhow::anyhow!(
                                            "STT model verification failed after model bundle install"
                                        ))
                                    } else {
                                        Ok(())
                                    }
                                }),
                            Err(error) => Err(error),
                        }
                    }
                    ModelCategory::Llm => {
                        llm_model_manager.download_model(&llm_id).await.map(|_| {
                            if !llm_model_manager.is_model_ready(&llm_id) {
                                Err(anyhow::anyhow!("LLM model verification failed"))
                            } else {
                                Ok(())
                            }
                        })
                    }
                    ModelCategory::Tts => tts_manager.download_model(&tts_id).await.map(|_| {
                        if !tts_manager.is_model_ready(&tts_id) {
                            Err(anyhow::anyhow!("TTS model verification failed"))
                        } else {
                            Ok(())
                        }
                    }),
                };

                match category_result {
                    Ok(Ok(())) => {
                        update_category(&category, CategoryLifecycleStatus::Installing, None);

                        if let Err(err) =
                            Self::promote_category_install_marker(&app_handle, &category)
                        {
                            update_category(
                                &category,
                                CategoryLifecycleStatus::Failed,
                                Some(err.to_string()),
                            );
                            continue;
                        }

                        update_category(&category, CategoryLifecycleStatus::Verifying, None);
                        update_category(&category, CategoryLifecycleStatus::Ready, None);

                        if let Some(install_path) = category_install_path(&app_handle, &category) {
                            let record = CategoryInstallRecord {
                                category: category.clone(),
                                installed_model_id: match category {
                                    ModelCategory::Stt => stt_id.clone(),
                                    ModelCategory::Llm => llm_id.clone(),
                                    ModelCategory::Tts => tts_id.clone(),
                                },
                                installed_version: category_version(&category),
                                install_path,
                                installed_at: chrono::Utc::now().to_rfc3339(),
                                verified_at: Some(chrono::Utc::now().to_rfc3339()),
                                sha256_verified: false,
                                probe_verified: true,
                                last_error: None,
                            };
                            let _ = registry.update_record(record);
                        }
                    }
                    Ok(Err(err)) | Err(err) => {
                        update_category(
                            &category,
                            CategoryLifecycleStatus::Failed,
                            Some(format_category_error(&category, &err.to_string())),
                        );
                    }
                }
            }

            let all_ready = state
                .categories
                .iter()
                .all(|category| category.status == CategoryLifecycleStatus::Ready);
            state.boot_phase = if all_ready {
                BootPhase::Ready
            } else {
                BootPhase::Error
            };
            state.can_retry = !all_ready;

            if all_ready {
                Self::ensure_default_model_selections_if_missing(
                    &app_handle,
                    &stt_id,
                    &llm_id,
                    &tts_id,
                );
            }

            Self::persist_and_emit_state(&app_handle, &active_state, state);
        });

        Ok(StartProvisioningResponse {
            accepted: true,
            session_id: Some(session_id),
            message: Some("Retrying failed provisioning categories".to_string()),
        })
    }

    pub fn get_model_provisioning_state(&self) -> Result<ProvisioningState> {
        if let Some(state) = self.active_state.lock().unwrap().clone() {
            return Ok(state);
        }

        let categories = self.build_category_states();
        let session_id = Uuid::new_v4().to_string();
        let all_ready = categories
            .iter()
            .all(|category| category.status == CategoryLifecycleStatus::Ready);
        Ok(ProvisioningState {
            session_id,
            boot_phase: if all_ready {
                BootPhase::Ready
            } else {
                BootPhase::Checking
            },
            categories,
            can_retry: !all_ready,
        })
    }
}
