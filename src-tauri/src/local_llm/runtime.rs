use crate::managers::debug_logs::{
    DebugLogSeverity, DebugLogsManager, TelemetryEventInput, TelemetryOutcome, TelemetryStage,
};
use std::path::{Path, PathBuf};
#[cfg(target_os = "windows")]
use std::collections::hash_map::DefaultHasher;
#[cfg(target_os = "windows")]
use std::fs;
#[cfg(target_os = "windows")]
use std::hash::Hasher;
#[cfg(target_os = "windows")]
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Manager};

fn emit_runtime_telemetry(
    app: &AppHandle,
    outcome: TelemetryOutcome,
    level: DebugLogSeverity,
    message: &str,
) {
    if let Some(debug_logs_manager) = app.try_state::<std::sync::Arc<DebugLogsManager>>() {
        let _ = debug_logs_manager.push_telemetry_event(TelemetryEventInput {
            level,
            event: "llm.runtime".to_string(),
            stage: TelemetryStage::System,
            outcome,
            tag: "architectural.manager".to_string(),
            message: message.to_string(),
            source: Some("local_llm.runtime".to_string()),
            context: None,
            session_id: None,
            entity_ids: None,
            duration_ms: None,
            error: None,
            safe_context: None,
        });
    }
}

#[cfg(target_os = "windows")]
const REQUIRED_DLLS: [&str; 4] = ["llama.dll", "ggml.dll", "ggml-base.dll", "ggml-cpu.dll"];

pub fn prepare_llama_server_binary_for_spawn(
    app: &AppHandle,
    server_binary: &Path,
) -> Result<PathBuf, String> {
    emit_runtime_telemetry(
        app,
        TelemetryOutcome::Started,
        DebugLogSeverity::Debug,
        "Preparing llama runtime for spawn",
    );

    #[cfg(target_os = "windows")]
    {
        validate_windows_runtime(server_binary)?;
        let staged = if cfg!(debug_assertions) {
            stage_windows_runtime_for_dev(app, server_binary)?
        } else {
            stage_windows_runtime(app, server_binary)?
        };
        emit_runtime_telemetry(
            app,
            TelemetryOutcome::Success,
            DebugLogSeverity::Info,
            "Prepared llama runtime for spawn",
        );
        return Ok(staged);
    }

    #[cfg(not(target_os = "windows"))]
    {
        let _ = app;
        Ok(server_binary.to_path_buf())
    }
}

#[cfg(target_os = "windows")]
fn validate_windows_runtime(server_binary: &Path) -> Result<(), String> {
    let mut missing = Vec::new();
    let Some(source_dir) = server_binary.parent() else {
        return Err("llama-server path has no parent directory".to_string());
    };

    for dll in REQUIRED_DLLS {
        if !source_dir.join(dll).exists() {
            missing.push(dll);
        }
    }

    if !missing.is_empty() {
        return Err(format!(
            "llama-server runtime dependency missing: {}. Ensure these DLLs are bundled next to llama-server.exe in {}.",
            missing.join(", "),
            source_dir.display()
        ));
    }

    Ok(())
}

#[cfg(target_os = "windows")]
fn stage_windows_runtime(app: &AppHandle, server_binary: &Path) -> Result<PathBuf, String> {
    let Some(source_dir) = server_binary.parent() else {
        return Err("llama-server path has no parent directory".to_string());
    };

    let files_to_stage = collect_runtime_files(source_dir)?;
    let stamp = runtime_stamp(source_dir, &files_to_stage)?;

    let runtime_root = app
        .path()
        .app_data_dir()
        .map_err(|e| format!("Failed to resolve app data dir for llama runtime: {e}"))?
        .join("llama-runtime");
    fs::create_dir_all(&runtime_root).map_err(|e| {
        format!(
            "Failed to create llama runtime root {}: {e}",
            runtime_root.display()
        )
    })?;

    let version_dir = runtime_root.join(format!("runtime-{stamp}"));
    if !version_dir.exists() {
        let pid = std::process::id();
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .ok()
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let staging_dir = runtime_root.join(format!(".staging-{pid}-{nanos}"));

        fs::create_dir_all(&staging_dir).map_err(|e| {
            format!(
                "Failed to create temporary llama runtime dir {}: {e}",
                staging_dir.display()
            )
        })?;

        for file_name in &files_to_stage {
            let src = source_dir.join(file_name);
            let dst = staging_dir.join(file_name);
            fs::copy(&src, &dst).map_err(|e| {
                format!(
                    "Failed to copy runtime file {} to {}: {e}",
                    src.display(),
                    dst.display()
                )
            })?;
        }

        if let Err(err) = fs::rename(&staging_dir, &version_dir) {
            if version_dir.exists() {
                let _ = fs::remove_dir_all(&staging_dir);
            } else {
                return Err(format!(
                    "Failed to finalize llama runtime dir {}: {err}",
                    version_dir.display()
                ));
            }
        }
    }

    let staged_binary = version_dir.join("llama-server.exe");
    if !staged_binary.exists() {
        return Err(format!(
            "Staged llama-server binary missing: {}",
            staged_binary.display()
        ));
    }

    Ok(staged_binary)
}

#[cfg(target_os = "windows")]
fn stage_windows_runtime_for_dev(app: &AppHandle, server_binary: &Path) -> Result<PathBuf, String> {
    let Some(source_dir) = server_binary.parent() else {
        return Err("llama-server path has no parent directory".to_string());
    };

    let files_to_stage = collect_runtime_files(source_dir)?;
    let stamp = runtime_stamp(source_dir, &files_to_stage)?;

    let runtime_root = app
        .path()
        .app_data_dir()
        .map_err(|e| format!("Failed to resolve app data dir for llama runtime: {e}"))?
        .join("llama-runtime");
    fs::create_dir_all(&runtime_root).map_err(|e| {
        format!(
            "Failed to create llama runtime root {}: {e}",
            runtime_root.display()
        )
    })?;

    cleanup_dev_runtime_dirs(&runtime_root, 4);

    let pid = std::process::id();
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dev_dir = runtime_root.join(format!("runtime-{stamp}-dev-{pid}-{nanos}"));

    fs::create_dir_all(&dev_dir).map_err(|e| {
        format!(
            "Failed to create dev runtime dir {}: {e}",
            dev_dir.display()
        )
    })?;

    for file_name in &files_to_stage {
        let src = source_dir.join(file_name);
        let dst = dev_dir.join(file_name);
        fs::copy(&src, &dst).map_err(|e| {
            format!(
                "Failed to copy runtime file {} to {}: {e}",
                src.display(),
                dst.display()
            )
        })?;
    }

    let staged_binary = dev_dir.join("llama-server.exe");
    if !staged_binary.exists() {
        return Err(format!(
            "Staged llama-server binary missing: {}",
            staged_binary.display()
        ));
    }

    Ok(staged_binary)
}

#[cfg(target_os = "windows")]
fn cleanup_dev_runtime_dirs(runtime_root: &Path, keep_latest: usize) {
    let Ok(entries) = fs::read_dir(runtime_root) else {
        return;
    };

    let mut dev_dirs: Vec<(PathBuf, SystemTime)> = Vec::new();

    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }

        let Some(name) = path.file_name().and_then(|v| v.to_str()) else {
            continue;
        };

        if name.starts_with(".staging-") {
            let _ = fs::remove_dir_all(&path);
            continue;
        }

        if name.starts_with("runtime-") && name.contains("-dev-") {
            let modified = fs::metadata(&path)
                .and_then(|metadata| metadata.modified())
                .unwrap_or(UNIX_EPOCH);
            dev_dirs.push((path, modified));
        }
    }

    dev_dirs.sort_by(|a, b| b.1.cmp(&a.1));
    for (path, _) in dev_dirs.into_iter().skip(keep_latest) {
        let _ = fs::remove_dir_all(path);
    }
}

#[cfg(target_os = "windows")]
fn collect_runtime_files(source_dir: &Path) -> Result<Vec<String>, String> {
    let mut files = Vec::new();

    let server_name = "llama-server.exe";
    if !source_dir.join(server_name).exists() {
        return Err(format!(
            "llama-server binary not found in source runtime dir {}",
            source_dir.display()
        ));
    }
    files.push(server_name.to_string());

    let entries = fs::read_dir(source_dir).map_err(|e| {
        format!(
            "Failed to read llama runtime source dir {}: {e}",
            source_dir.display()
        )
    })?;

    for entry in entries {
        let entry = entry.map_err(|e| format!("Failed to read llama runtime entry: {e}"))?;
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let Some(name) = path.file_name().and_then(|v| v.to_str()) else {
            continue;
        };
        if name.eq_ignore_ascii_case(server_name) {
            continue;
        }
        if path
            .extension()
            .and_then(|ext| ext.to_str())
            .map(|ext| ext.eq_ignore_ascii_case("dll"))
            .unwrap_or(false)
        {
            files.push(name.to_string());
        }
    }

    files.sort_unstable();
    Ok(files)
}

#[cfg(target_os = "windows")]
fn runtime_stamp(source_dir: &Path, files: &[String]) -> Result<String, String> {
    let mut hasher = DefaultHasher::new();

    for file_name in files {
        let path = source_dir.join(file_name);
        hasher.write(file_name.as_bytes());
        let bytes = fs::read(&path)
            .map_err(|e| format!("Failed to read runtime file {}: {e}", path.display()))?;
        hasher.write_u64(bytes.len() as u64);
        hasher.write(&bytes);
    }

    Ok(format!("{:016x}", hasher.finish()))
}
