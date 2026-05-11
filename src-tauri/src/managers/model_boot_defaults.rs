use crate::managers::model_boot_types::{
    ManifestCategoryEntry, ModelCategory, ProvisioningManifest,
};

pub fn default_provisioning_manifest() -> ProvisioningManifest {
    ProvisioningManifest {
        manifest_version: "2026.02.13".to_string(),
        updated_at: "2026-02-13T00:00:00Z".to_string(),
        categories: vec![
            ManifestCategoryEntry {
                category: ModelCategory::Stt,
                model_id: "parakeet-tdt-0.6b-v3".to_string(),
                version: "int8-v3".to_string(),
                url: "https://blob.handy.computer/parakeet-v3-int8.tar.gz".to_string(),
                sha256: None,
                bytes: None,
                install_subdir: "models".to_string(),
                entrypoint: "parakeet-tdt-0.6b-v3-int8".to_string(),
                probe_kind: "engine_open".to_string(),
            },
            ManifestCategoryEntry {
                category: ModelCategory::Llm,
                model_id: "llama-3.2-3b-instruct-q5_k_m".to_string(),
                version: "q5_k_m".to_string(),
                url: "https://huggingface.co/QuantFactory/Llama-3.2-3B-Instruct-GGUF/resolve/main/Llama-3.2-3B-Instruct.Q5_K_M.gguf".to_string(),
                sha256: None,
                bytes: None,
                install_subdir: "llm_models".to_string(),
                entrypoint: "Llama-3.2-3B-Instruct.Q5_K_M.gguf".to_string(),
                probe_kind: "file_check".to_string(),
            },
            ManifestCategoryEntry {
                category: ModelCategory::Tts,
                model_id: "piper-en-us-joe-medium".to_string(),
                version: "medium".to_string(),
                url: "https://huggingface.co/rhasspy/piper-voices/blob/main/en/en_US/joe/medium/en_US-joe-medium.onnx".to_string(),
                sha256: None,
                bytes: None,
                install_subdir: "tts_models".to_string(),
                entrypoint: "model.onnx".to_string(),
                probe_kind: "command_probe".to_string(),
            },
        ],
    }
}
