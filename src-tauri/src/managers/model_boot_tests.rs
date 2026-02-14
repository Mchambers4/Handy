use super::model_boot::{
    categories_to_provision, failed_categories, requires_provisioning, status_from_probe,
};
use super::model_boot_types::{CategoryLifecycleStatus, CategoryState, ModelCategory};

fn category(category: ModelCategory, status: CategoryLifecycleStatus) -> CategoryState {
    CategoryState {
        category,
        status,
        progress_percent: None,
        downloaded_bytes: None,
        total_bytes: None,
        error_message: None,
    }
}

#[test]
fn boot_requires_provisioning_when_any_category_not_ready() {
    let categories = vec![
        category(ModelCategory::Stt, CategoryLifecycleStatus::Ready),
        category(ModelCategory::Llm, CategoryLifecycleStatus::Queued),
        category(ModelCategory::Tts, CategoryLifecycleStatus::Ready),
    ];

    assert!(requires_provisioning(&categories));
}

#[test]
fn boot_does_not_require_provisioning_when_all_categories_ready() {
    let categories = vec![
        category(ModelCategory::Stt, CategoryLifecycleStatus::Ready),
        category(ModelCategory::Llm, CategoryLifecycleStatus::Ready),
        category(ModelCategory::Tts, CategoryLifecycleStatus::Ready),
    ];

    assert!(!requires_provisioning(&categories));
}

#[test]
fn repair_only_policy_keeps_ready_categories_ready() {
    assert_eq!(status_from_probe(true), CategoryLifecycleStatus::Ready);
    assert_eq!(status_from_probe(false), CategoryLifecycleStatus::Queued);
}

#[test]
fn selective_repair_targets_only_non_ready_categories() {
    let categories = vec![
        category(ModelCategory::Stt, CategoryLifecycleStatus::Ready),
        category(ModelCategory::Llm, CategoryLifecycleStatus::Failed),
        category(ModelCategory::Tts, CategoryLifecycleStatus::Queued),
    ];

    let to_repair = categories_to_provision(&categories);

    assert_eq!(to_repair, vec![ModelCategory::Llm, ModelCategory::Tts]);
}

#[test]
fn corrupted_artifact_is_not_marked_ready() {
    let status = status_from_probe(false);
    assert_ne!(status, CategoryLifecycleStatus::Ready);
}

#[test]
fn failure_to_retry_transition_targets_failed_categories_only() {
    let categories = vec![
        category(ModelCategory::Stt, CategoryLifecycleStatus::Ready),
        category(ModelCategory::Llm, CategoryLifecycleStatus::Failed),
        category(ModelCategory::Tts, CategoryLifecycleStatus::Failed),
    ];

    let retry_set = failed_categories(&categories);

    assert_eq!(retry_set, vec![ModelCategory::Llm, ModelCategory::Tts]);
}
