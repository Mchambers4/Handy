#[allow(dead_code)]
#[path = "../../src/managers/model_bundle.rs"]
mod model_bundle;

use model_bundle::ModelBundleManager;
use std::fs::{self, File};
use std::io::Write;
use tempfile::TempDir;
use zip::write::FileOptions;

#[test]
fn extraction_rejects_path_traversal_entries() {
    let temp = TempDir::new().expect("temp dir");
    let zip_path = temp.path().join("malicious.zip");

    let zip_file = File::create(&zip_path).expect("zip create");
    let mut zip = zip::ZipWriter::new(zip_file);
    let options: FileOptions<'_, ()> = FileOptions::default();

    zip.start_file("../escape.txt", options)
        .expect("malicious entry");
    zip.write_all(b"oops").expect("write bytes");
    zip.finish().expect("finish zip");

    let app_data = temp.path().join("appdata");
    fs::create_dir_all(&app_data).expect("appdata");

    let err = ModelBundleManager::extract_bundle_zip(&zip_path, &app_data, None, None)
        .expect_err("zipslip should be rejected");

    assert!(err.to_string().contains("Unsafe archive entry path"));
}
