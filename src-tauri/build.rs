fn main() {
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    build_apple_intelligence_bridge();

    if cfg!(feature = "internal-llm") {
        build_llama_cpp();
    } else {
        println!("cargo:warning=internal-llm feature disabled; skipping llama.cpp build");
    }
    copy_bundled_piper_binary();
    generate_tray_translations();

    tauri_build::build()
}

fn is_debug_build() -> bool {
    std::env::var("PROFILE").ok().as_deref() == Some("debug")
        || std::env::var("CARGO_CFG_DEBUG_ASSERTIONS").ok().is_some()
}

fn env_truthy(name: &str) -> bool {
    std::env::var(name)
        .ok()
        .map(|value| {
            matches!(
                value.trim().to_ascii_lowercase().as_str(),
                "1" | "true" | "yes" | "on"
            )
        })
        .unwrap_or(false)
}

fn should_fail_fast_on_dll_copy_error() -> bool {
    is_debug_build() && env_truthy("HANDY_DLL_COPY_FAIL_FAST")
}

#[cfg(target_os = "windows")]
fn report_windows_dll_copy_error(
    source: &std::path::Path,
    destination: &std::path::Path,
    err: &std::io::Error,
) {
    println!(
        "cargo:warning=ERROR: DLL copy failed: {} -> {} ({})",
        source.display(),
        destination.display(),
        err
    );

    if should_fail_fast_on_dll_copy_error() {
        panic!(
            "HANDY_DLL_COPY_FAIL_FAST=1 set and DLL copy failed: {} -> {} ({})",
            source.display(),
            destination.display(),
            err
        );
    }
}

#[cfg(not(target_os = "windows"))]
fn report_windows_dll_copy_error(
    source: &std::path::Path,
    destination: &std::path::Path,
    err: &std::io::Error,
) {
    let _ = (source, destination, err);
}

fn copy_bundled_piper_binary() {
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::process::Command;

    println!("cargo:rerun-if-env-changed=HANDY_PIPER_PATH");
    println!("cargo:rerun-if-env-changed=PIPER_PATH");

    let binary_name = if cfg!(target_os = "windows") {
        "piper.exe"
    } else {
        "piper"
    };

    let env_configured = ["HANDY_PIPER_PATH", "PIPER_PATH"]
        .into_iter()
        .find_map(|key| {
            std::env::var(key)
                .ok()
                .map(|value| value.trim().to_string())
                .filter(|value| !value.is_empty())
                .map(PathBuf::from)
        });

    let path_from_python = || -> Option<PathBuf> {
        let candidates: [(&str, Vec<&str>); 3] = [
            (
                "python",
                vec![
                    "-c",
                    "import os,sysconfig; print(os.path.join(sysconfig.get_path('scripts') or '', 'piper.exe' if os.name=='nt' else 'piper'))",
                ],
            ),
            (
                "python3",
                vec![
                    "-c",
                    "import os,sysconfig; print(os.path.join(sysconfig.get_path('scripts') or '', 'piper.exe' if os.name=='nt' else 'piper'))",
                ],
            ),
            (
                "py",
                vec![
                    "-c",
                    "import os,sysconfig; print(os.path.join(sysconfig.get_path('scripts') or '', 'piper.exe' if os.name=='nt' else 'piper'))",
                ],
            ),
        ];

        for (cmd, args) in candidates {
            let output = Command::new(cmd).args(args).output();
            let Ok(output) = output else {
                continue;
            };
            if !output.status.success() {
                continue;
            }

            let candidate = String::from_utf8_lossy(&output.stdout).trim().to_string();
            if candidate.is_empty() {
                continue;
            }

            let path = PathBuf::from(candidate);
            if path.exists() {
                return Some(path);
            }
        }

        None
    };

    let path_from_path_env = || -> Option<PathBuf> {
        let path_env = std::env::var_os("PATH")?;
        let paths = std::env::split_paths(&path_env);
        for dir in paths {
            let candidate = dir.join(binary_name);
            if candidate.exists() {
                return Some(candidate);
            }
        }
        None
    };

    let path_from_workspace_venv = || -> Option<PathBuf> {
        let manifest_dir = std::env::var("CARGO_MANIFEST_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|_| Path::new(".").to_path_buf());
        let repo_root = manifest_dir
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or(manifest_dir);

        let candidates = if cfg!(target_os = "windows") {
            vec![repo_root.join(".venv").join("Scripts").join("piper.exe")]
        } else {
            vec![repo_root.join(".venv").join("bin").join("piper")]
        };

        candidates.into_iter().find(|path| path.exists())
    };

    let configured = env_configured.or_else(path_from_workspace_venv);

    let source_binary = configured
        .map(|path| {
            if path.is_dir() {
                path.join(binary_name)
            } else {
                path
            }
        })
        .filter(|path| path.exists())
        .or_else(path_from_path_env)
        .or_else(path_from_python);

    let Some(source_binary) = source_binary else {
        println!(
            "cargo:warning=Piper binary not found. Set HANDY_PIPER_PATH (or PIPER_PATH), install piper on PATH, or install in a local .venv."
        );
        return;
    };

    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| Path::new(".").to_path_buf());
    let resources_dir = manifest_dir.join("resources").join("piper");
    if let Err(err) = fs::create_dir_all(&resources_dir) {
        println!(
            "cargo:warning=Failed to create resources/piper directory: {}",
            err
        );
        return;
    }

    let output_binary = resources_dir.join(binary_name);
    fn copy_if_different(source: &Path, destination: &Path) -> std::io::Result<bool> {
        if destination.exists() {
            let src_bytes = std::fs::read(source)?;
            let dst_bytes = std::fs::read(destination)?;
            if src_bytes == dst_bytes {
                return Ok(false);
            }
        }

        std::fs::copy(source, destination)?;
        Ok(true)
    }

    if let Err(err) = copy_if_different(&source_binary, &output_binary) {
        println!(
            "cargo:warning=Failed to copy bundled Piper binary from {} to {}: {}",
            source_binary.display(),
            output_binary.display(),
            err
        );
        return;
    }

    if env_truthy("HANDY_VERBOSE_BUILD") {
        eprintln!("Bundled Piper binary from {}", source_binary.display());
    }

    copy_piper_runtime_assets(&source_binary, &resources_dir);

    #[cfg(target_os = "windows")]
    {
        if let Some(source_dir) = source_binary.parent() {
            if let Ok(entries) = fs::read_dir(source_dir) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if path
                        .extension()
                        .and_then(|ext| ext.to_str())
                        .map(|ext| ext.eq_ignore_ascii_case("dll"))
                        .unwrap_or(false)
                    {
                        if let Some(file_name) = path.file_name() {
                            let target = resources_dir.join(file_name);
                            if let Err(err) = copy_if_different(&path, &target) {
                                println!(
                                    "cargo:warning=Failed to copy Piper dependency {}: {}",
                                    path.display(),
                                    err
                                );
                            }
                        }
                    }
                }
            }
        }
    }
}

fn copy_piper_runtime_assets(source_binary: &std::path::Path, resources_dir: &std::path::Path) {
    use std::path::{Path, PathBuf};
    use std::process::Command;

    fn copy_dir_recursive(source: &Path, destination: &Path) -> std::io::Result<()> {
        fn copy_if_different(source: &Path, destination: &Path) -> std::io::Result<bool> {
            if destination.exists() {
                let src_meta = std::fs::metadata(source)?;
                let dst_meta = std::fs::metadata(destination)?;

                if src_meta.len() == dst_meta.len() {
                    let src_bytes = std::fs::read(source)?;
                    let dst_bytes = std::fs::read(destination)?;
                    if src_bytes == dst_bytes {
                        return Ok(false);
                    }
                }
            }

            std::fs::copy(source, destination)?;
            Ok(true)
        }

        std::fs::create_dir_all(destination)?;

        for entry in std::fs::read_dir(source)? {
            let entry = entry?;
            let source_path = entry.path();
            let destination_path = destination.join(entry.file_name());

            if source_path.is_dir() {
                copy_dir_recursive(&source_path, &destination_path)?;
            } else {
                let _ = copy_if_different(&source_path, &destination_path)?;
            }
        }

        Ok(())
    }

    let mut candidates: Vec<PathBuf> = Vec::new();

    let path_from_python_package = || -> Option<PathBuf> {
        let candidates: [(&str, Vec<&str>); 3] = [
            (
                "python",
                vec![
                    "-c",
                    "import importlib.util,pathlib; spec=importlib.util.find_spec('piper'); print((pathlib.Path(spec.origin).parent / 'espeak-ng-data') if spec and spec.origin else '')",
                ],
            ),
            (
                "python3",
                vec![
                    "-c",
                    "import importlib.util,pathlib; spec=importlib.util.find_spec('piper'); print((pathlib.Path(spec.origin).parent / 'espeak-ng-data') if spec and spec.origin else '')",
                ],
            ),
            (
                "py",
                vec![
                    "-c",
                    "import importlib.util,pathlib; spec=importlib.util.find_spec('piper'); print((pathlib.Path(spec.origin).parent / 'espeak-ng-data') if spec and spec.origin else '')",
                ],
            ),
        ];

        for (cmd, args) in candidates {
            let output = Command::new(cmd).args(args).output();
            let Ok(output) = output else {
                continue;
            };
            if !output.status.success() {
                continue;
            }

            let candidate = String::from_utf8_lossy(&output.stdout).trim().to_string();
            if candidate.is_empty() {
                continue;
            }

            let path = PathBuf::from(candidate);
            if path.exists() {
                return Some(path);
            }
        }

        None
    };

    if let Some(source_dir) = source_binary.parent() {
        candidates.push(source_dir.join("espeak-ng-data"));

        if let Some(prefix_dir) = source_dir.parent() {
            #[cfg(target_os = "windows")]
            {
                candidates.push(
                    prefix_dir
                        .join("Lib")
                        .join("site-packages")
                        .join("piper")
                        .join("espeak-ng-data"),
                );
                candidates.push(
                    prefix_dir
                        .join("site-packages")
                        .join("piper")
                        .join("espeak-ng-data"),
                );
            }

            #[cfg(not(target_os = "windows"))]
            {
                candidates.push(
                    prefix_dir
                        .join("lib")
                        .join("site-packages")
                        .join("piper")
                        .join("espeak-ng-data"),
                );
            }
        }
    }

    if let Ok(manifest_dir) = std::env::var("CARGO_MANIFEST_DIR") {
        let manifest_dir = PathBuf::from(manifest_dir);
        if let Some(repo_root) = manifest_dir.parent() {
            candidates.push(
                repo_root
                    .join(".venv")
                    .join("Lib")
                    .join("site-packages")
                    .join("piper")
                    .join("espeak-ng-data"),
            );
        }
    }

    if let Some(path) = path_from_python_package() {
        candidates.push(path);
    }

    let source_assets = candidates.into_iter().find(|path| path.exists());
    let Some(source_assets) = source_assets else {
        println!(
            "cargo:warning=Piper runtime assets not found (missing espeak-ng-data). Bundled piper may fail at runtime."
        );
        return;
    };

    let destination_assets = resources_dir.join("espeak-ng-data");
    if let Err(err) = copy_dir_recursive(&source_assets, &destination_assets) {
        println!(
            "cargo:warning=Failed to copy Piper runtime assets from {} to {}: {}",
            source_assets.display(),
            destination_assets.display(),
            err
        );
    }
}

fn build_llama_cpp() {
    use std::path::Path;

    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|_| Path::new(".").to_path_buf());
    let shim_path = manifest_dir
        .join("src")
        .join("local_llm")
        .join("llama_shim.cpp");

    let llama_dir = Path::new("../third_party/llama.cpp");
    if !llama_dir.exists() {
        println!(
            "cargo:warning=llama.cpp not found at {} (skipping build)",
            llama_dir.display()
        );
        return;
    }

    println!("cargo:rerun-if-changed={}", shim_path.display());

    println!(
        "cargo:rerun-if-changed={}",
        llama_dir.join("CMakeLists.txt").display()
    );
    println!(
        "cargo:rerun-if-changed={}",
        llama_dir.join("ggml").join("CMakeLists.txt").display()
    );

    let mut config = cmake::Config::new(llama_dir);
    config
        .define("BUILD_SHARED_LIBS", "ON")
        .define("LLAMA_OPENSSL", "OFF")
        .define("GGML_BACKEND_DL", "ON")
        // llama.cpp CMake rejects GGML_NATIVE + GGML_BACKEND_DL.
        // We rely on backend dynamic loading for llama-server, so force GGML_NATIVE off.
        .define("GGML_NATIVE", "OFF")
        .define("LLAMA_BUILD_TESTS", "OFF")
        .define("LLAMA_BUILD_EXAMPLES", "OFF")
        .define("LLAMA_BUILD_SERVER", "ON")
        .define("LLAMA_BUILD_BENCHMARK", "OFF")
        .define("GGML_OPENMP", "OFF");

    // MSBuild can intermittently crash (MSB4166) with high parallelism when building llama.cpp/ggml.
    // The `cmake` crate forwards `NUM_JOBS` to `cmake --build --parallel`.
    if cfg!(target_os = "windows") {
        let jobs = std::env::var("HANDY_LLAMA_CMAKE_NUM_JOBS").unwrap_or_else(|_| "8".to_string());
        std::env::set_var("NUM_JOBS", jobs);
    }

    if cfg!(target_os = "windows") {
        config.define("CMAKE_MSVC_RUNTIME_LIBRARY", "MultiThreadedDLL");
    }

    let dst = config.build();
    println!(
        "cargo:rustc-link-search=native={}",
        dst.join("lib").display()
    );
    println!("cargo:rustc-link-lib=dylib=llama");
    println!("cargo:rustc-link-lib=dylib=ggml");
    println!("cargo:rustc-link-lib=dylib=ggml-base");

    if cfg!(target_os = "windows") {
        let manifest_dir = std::env::var("CARGO_MANIFEST_DIR")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|_| Path::new(".").to_path_buf());
        let target_dir = manifest_dir.join("target");
        let profile = std::env::var("PROFILE").unwrap_or_else(|_| "debug".to_string());
        let output_dir = target_dir.join(&profile);

        if let Err(err) = std::fs::create_dir_all(&output_dir) {
            println!(
                "cargo:warning=ERROR: Failed to create target output directory for DLL copies {}: {}",
                output_dir.display(),
                err
            );
            if should_fail_fast_on_dll_copy_error() {
                panic!(
                    "HANDY_DLL_COPY_FAIL_FAST=1 set and output directory creation failed: {}",
                    err
                );
            }
        }

        let candidate_dirs = [dst.join("bin"), dst.join("lib")];
        let mut missing_dlls: Vec<&str> = Vec::new();
        let mut failed_dll_copies = 0usize;
        for dll_name in ["llama.dll", "ggml.dll", "ggml-base.dll", "ggml-cpu.dll"] {
            let mut found_path = None;
            for dir in &candidate_dirs {
                let candidate = dir.join(dll_name);
                if candidate.exists() {
                    found_path = Some(candidate);
                    break;
                }
            }

            let Some(source_path) = found_path else {
                missing_dlls.push(dll_name);
                println!(
                    "cargo:warning=ERROR: Missing expected llama runtime DLL in build output: {}",
                    dll_name
                );
                continue;
            };

            let destination_path = output_dir.join(dll_name);
            if let Err(err) = std::fs::copy(&source_path, &destination_path) {
                failed_dll_copies += 1;
                report_windows_dll_copy_error(&source_path, &destination_path, &err);
            }
        }

        if is_debug_build() && (!missing_dlls.is_empty() || failed_dll_copies > 0) {
            println!(
                "cargo:warning=DEBUG lock-probe hint: llama DLL staging had issues (missing: {}, copy failures: {}). Set HANDY_DLL_COPY_FAIL_FAST=1 to fail immediately.",
                missing_dlls.len(),
                failed_dll_copies
            );
        }
    }

    copy_llama_server_binary(&dst, &manifest_dir);

    cc::Build::new()
        .cpp(true)
        .file(&shim_path)
        .include(llama_dir.join("include"))
        .include(llama_dir.join("ggml").join("include"))
        .compile("handy_llama_shim");
}

fn copy_llama_server_binary(build_dir: &std::path::Path, manifest_dir: &std::path::Path) {
    use std::env;
    use std::fs;
    use std::path::PathBuf;

    if env::var("TAURI_ENV").ok().as_deref() == Some("dev")
        || env::var("PROFILE").ok().as_deref() == Some("debug")
        || env::var("CARGO_CFG_DEBUG_ASSERTIONS").ok().is_some()
    {
        return;
    }

    let (server_name, output_name) = if cfg!(target_os = "windows") {
        ("llama-server.exe", "llama-server.exe")
    } else {
        ("llama-server", "llama-server")
    };

    let candidate_dirs: Vec<PathBuf> = vec![
        build_dir.join("bin"),
        build_dir.join("Release").join("bin"),
        build_dir.join("Debug").join("bin"),
        build_dir.join("RelWithDebInfo").join("bin"),
        build_dir.join("MinSizeRel").join("bin"),
    ];

    let mut found = None;
    for dir in candidate_dirs {
        let candidate = dir.join(server_name);
        if candidate.exists() {
            found = Some(candidate);
            break;
        }
    }

    let Some(server_path) = found else {
        println!("cargo:warning=llama-server binary not found in build output (skipping copy)");
        return;
    };

    let resources_dir = manifest_dir.join("resources").join("llama");
    if let Err(err) = fs::create_dir_all(&resources_dir) {
        println!("cargo:warning=Failed to create resources/llama directory: {err}");
        return;
    }

    let output_path = resources_dir.join(output_name);
    let should_copy = match (fs::metadata(&server_path), fs::metadata(&output_path)) {
        (Ok(src_meta), Ok(dst_meta)) => {
            let size_changed = src_meta.len() != dst_meta.len();
            let src_newer = match (src_meta.modified(), dst_meta.modified()) {
                (Ok(src_time), Ok(dst_time)) => src_time > dst_time,
                _ => false,
            };
            size_changed || src_newer
        }
        (Ok(_), Err(_)) => true,
        _ => false,
    };

    if should_copy {
        if let Err(err) = fs::copy(&server_path, &output_path) {
            println!("cargo:warning=Failed to copy llama-server: {err}");
        }
    }

    #[cfg(target_os = "windows")]
    {
        copy_llama_server_runtime_dlls(&server_path, &resources_dir);
    }
}

#[cfg(target_os = "windows")]
fn copy_llama_server_runtime_dlls(server_path: &std::path::Path, resources_dir: &std::path::Path) {
    use std::fs;

    let Some(server_dir) = server_path.parent() else {
        println!("cargo:warning=Failed to resolve llama-server directory");
        return;
    };

    let Ok(entries) = fs::read_dir(server_dir) else {
        println!("cargo:warning=Failed to read llama-server directory for DLLs");
        return;
    };

    let mut attempted_copies = 0usize;
    let mut failed_copies = 0usize;

    for entry in entries.flatten() {
        let path = entry.path();
        if path
            .extension()
            .and_then(|ext| ext.to_str())
            .map(|ext| ext.eq_ignore_ascii_case("dll"))
            .unwrap_or(false)
        {
            let Some(file_name) = path.file_name() else {
                continue;
            };
            let output_path = resources_dir.join(file_name);
            attempted_copies += 1;
            if let Err(err) = fs::copy(&path, &output_path) {
                failed_copies += 1;
                report_windows_dll_copy_error(&path, &output_path, &err);
            }
        }
    }

    if failed_copies > 0 {
        println!(
            "cargo:warning=ERROR: llama-server runtime DLL copy completed with failures (attempted: {}, failed: {}).",
            attempted_copies,
            failed_copies
        );
    }
}

/// Generate tray menu translations from frontend locale files.
///
/// Source of truth: src/i18n/locales/*/translation.json
/// The English "tray" section defines the struct fields.
fn generate_tray_translations() {
    use std::collections::BTreeMap;
    use std::fs;
    use std::path::Path;

    let out_dir = std::env::var("OUT_DIR").unwrap();
    let locales_dir = Path::new("../src/i18n/locales");

    println!("cargo:rerun-if-changed=../src/i18n/locales");

    // Collect all locale translations
    let mut translations: BTreeMap<String, serde_json::Value> = BTreeMap::new();

    for entry in fs::read_dir(locales_dir).unwrap().flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }

        let lang = path.file_name().unwrap().to_str().unwrap().to_string();
        let json_path = path.join("translation.json");

        println!("cargo:rerun-if-changed={}", json_path.display());

        let content = fs::read_to_string(&json_path).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&content).unwrap();

        if let Some(tray) = parsed.get("tray").cloned() {
            translations.insert(lang, tray);
        }
    }

    // English defines the schema
    let english = translations.get("en").unwrap().as_object().unwrap();
    let fields: Vec<_> = english
        .keys()
        .map(|k| (camel_to_snake(k), k.clone()))
        .collect();

    // Generate code
    let mut out = String::from(
        "// Auto-generated from src/i18n/locales/*/translation.json - do not edit\n\n",
    );

    // Struct
    out.push_str("#[allow(dead_code)]\n#[derive(Debug, Clone)]\npub struct TrayStrings {\n");
    for (rust_field, _) in &fields {
        out.push_str(&format!("    pub {rust_field}: String,\n"));
    }
    out.push_str("}\n\n");

    // Static map
    out.push_str(
        "pub static TRANSLATIONS: Lazy<HashMap<&'static str, TrayStrings>> = Lazy::new(|| {\n",
    );
    out.push_str("    let mut m = HashMap::new();\n");

    for (lang, tray) in &translations {
        out.push_str(&format!("    m.insert(\"{lang}\", TrayStrings {{\n"));
        for (rust_field, json_key) in &fields {
            let val = tray.get(json_key).and_then(|v| v.as_str()).unwrap_or("");
            out.push_str(&format!(
                "        {rust_field}: \"{}\".to_string(),\n",
                escape_string(val)
            ));
        }
        out.push_str("    });\n");
    }

    out.push_str("    m\n});\n");

    fs::write(Path::new(&out_dir).join("tray_translations.rs"), out).unwrap();

    println!("cargo:rerun-if-changed=src/i18n/locales",);
}

fn camel_to_snake(s: &str) -> String {
    s.chars()
        .enumerate()
        .fold(String::new(), |mut acc, (i, c)| {
            if c.is_uppercase() && i > 0 {
                acc.push('_');
            }
            acc.push(c.to_lowercase().next().unwrap());
            acc
        })
}

fn escape_string(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
        .replace('\t', "\\t")
}

#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn build_apple_intelligence_bridge() {
    use std::env;
    use std::path::{Path, PathBuf};
    use std::process::Command;

    const REAL_SWIFT_FILE: &str = "swift/apple_intelligence.swift";
    const STUB_SWIFT_FILE: &str = "swift/apple_intelligence_stub.swift";
    const BRIDGE_HEADER: &str = "swift/apple_intelligence_bridge.h";

    println!("cargo:rerun-if-changed={REAL_SWIFT_FILE}");
    println!("cargo:rerun-if-changed={STUB_SWIFT_FILE}");
    println!("cargo:rerun-if-changed={BRIDGE_HEADER}");

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR not set"));
    let object_path = out_dir.join("apple_intelligence.o");
    let static_lib_path = out_dir.join("libapple_intelligence.a");

    let sdk_path = String::from_utf8(
        Command::new("xcrun")
            .args(["--sdk", "macosx", "--show-sdk-path"])
            .output()
            .expect("Failed to locate macOS SDK")
            .stdout,
    )
    .expect("SDK path is not valid UTF-8")
    .trim()
    .to_string();

    // Check if the SDK supports FoundationModels (required for Apple Intelligence)
    let framework_path =
        Path::new(&sdk_path).join("System/Library/Frameworks/FoundationModels.framework");
    let has_foundation_models = framework_path.exists();

    let source_file = if has_foundation_models {
        println!("cargo:warning=Building with Apple Intelligence support.");
        REAL_SWIFT_FILE
    } else {
        println!("cargo:warning=Apple Intelligence SDK not found. Building with stubs.");
        STUB_SWIFT_FILE
    };

    if !Path::new(source_file).exists() {
        panic!("Source file {} is missing!", source_file);
    }

    let swiftc_path = String::from_utf8(
        Command::new("xcrun")
            .args(["--find", "swiftc"])
            .output()
            .expect("Failed to locate swiftc")
            .stdout,
    )
    .expect("swiftc path is not valid UTF-8")
    .trim()
    .to_string();

    let toolchain_swift_lib = Path::new(&swiftc_path)
        .parent()
        .and_then(|p| p.parent())
        .map(|root| root.join("lib/swift/macosx"))
        .expect("Unable to determine Swift toolchain lib directory");
    let sdk_swift_lib = Path::new(&sdk_path).join("usr/lib/swift");

    // Use macOS 11.0 as deployment target for compatibility
    // The @available(macOS 26.0, *) checks in Swift handle runtime availability
    // Weak linking for FoundationModels is handled via cargo:rustc-link-arg below
    let status = Command::new("xcrun")
        .args([
            "swiftc",
            "-target",
            "arm64-apple-macosx11.0",
            "-sdk",
            &sdk_path,
            "-O",
            "-import-objc-header",
            BRIDGE_HEADER,
            "-c",
            source_file,
            "-o",
            object_path
                .to_str()
                .expect("Failed to convert object path to string"),
        ])
        .status()
        .expect("Failed to invoke swiftc for Apple Intelligence bridge");

    if !status.success() {
        panic!("swiftc failed to compile {source_file}");
    }

    let status = Command::new("libtool")
        .args([
            "-static",
            "-o",
            static_lib_path
                .to_str()
                .expect("Failed to convert static lib path to string"),
            object_path
                .to_str()
                .expect("Failed to convert object path to string"),
        ])
        .status()
        .expect("Failed to create static library for Apple Intelligence bridge");

    if !status.success() {
        panic!("libtool failed for Apple Intelligence bridge");
    }

    println!("cargo:rustc-link-search=native={}", out_dir.display());
    println!("cargo:rustc-link-lib=static=apple_intelligence");
    println!(
        "cargo:rustc-link-search=native={}",
        toolchain_swift_lib.display()
    );
    println!("cargo:rustc-link-search=native={}", sdk_swift_lib.display());
    println!("cargo:rustc-link-lib=framework=Foundation");

    if has_foundation_models {
        // Use weak linking so the app can launch on systems without FoundationModels
        println!("cargo:rustc-link-arg=-weak_framework");
        println!("cargo:rustc-link-arg=FoundationModels");
    }

    println!("cargo:rustc-link-arg=-Wl,-rpath,/usr/lib/swift");
}
