#[allow(dead_code)]
#[path = "../../src/managers/model_bundle.rs"]
mod model_bundle;

use model_bundle::ModelBundleManager;
use std::fs::{self, File};
use std::io::Write;
use tempfile::TempDir;
use zip::write::FileOptions;

#[test]
fn extraction_places_required_folders_and_validation_passes() {
    let temp = TempDir::new().expect("temp dir");
    let zip_path = temp.path().join("models.zip");

    let zip_file = File::create(&zip_path).expect("zip create");
    let mut zip = zip::ZipWriter::new(zip_file);
    let options: FileOptions<'_, ()> = FileOptions::default();

    zip.start_file("models/stt.bin", options).expect("stt file");
    zip.write_all(b"stt").expect("stt bytes");

    zip.start_file("tts_models/model.onnx", options)
        .expect("tts file");
    zip.write_all(b"tts").expect("tts bytes");

    zip.start_file("llm_models/model.gguf", options)
        .expect("llm file");
    zip.write_all(b"llm").expect("llm bytes");

    zip.finish().expect("zip finish");

    let app_data = temp.path().join("appdata");
    fs::create_dir_all(&app_data).expect("appdata");

    ModelBundleManager::extract_bundle_zip(&zip_path, &app_data, None, None)
        .expect("extract success");

    let folders = ModelBundleManager::validate_installed_folders(&app_data)
        .expect("validation success");

    assert!(folders.models.ends_with("models"));
    assert!(folders.tts_models.ends_with("tts_models"));
    assert!(folders.llm_models.ends_with("llm_models"));
}

#[test]
fn validation_fails_when_required_folder_missing() {
    let temp = TempDir::new().expect("temp dir");
    let app_data = temp.path().join("appdata");
    fs::create_dir_all(app_data.join("models")).expect("models");
    fs::create_dir_all(app_data.join("tts_models")).expect("tts_models");

    fs::write(app_data.join("models").join("a.bin"), b"x").expect("models file");
    fs::write(app_data.join("tts_models").join("a.onnx"), b"x").expect("tts file");

    let err = ModelBundleManager::validate_installed_folders(&app_data)
        .expect_err("llm_models should be required");
    assert!(err.to_string().contains("Missing required folder"));
}
