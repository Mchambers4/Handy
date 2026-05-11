#[cfg(test)]
mod tests {
    use crate::local_llm::runner::validate_model_path;
    use std::fs;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn validate_model_path_rejects_missing_path() {
        let result = validate_model_path(&Some("".to_string()));
        assert!(result.is_err());

        let result = validate_model_path(&Some("C:/missing-model.gguf".to_string()));
        assert!(result.is_err());
    }

    #[test]
    fn validate_model_path_accepts_existing_file() {
        let mut temp_path = PathBuf::from(std::env::temp_dir());
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system time before unix epoch")
            .as_millis();
        temp_path.push(format!("handy-local-llm-{timestamp}.gguf"));

        fs::write(&temp_path, "stub").expect("failed to create temp model file");
        let result = validate_model_path(&Some(temp_path.to_string_lossy().to_string()));
        let _ = fs::remove_file(&temp_path);

        assert!(result.is_ok());
    }
}
