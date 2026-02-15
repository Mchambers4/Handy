#[allow(dead_code)]
#[path = "../../src/managers/model_bundle.rs"]
mod model_bundle;

use httpmock::Method::GET;
use httpmock::MockServer;
use model_bundle::ModelBundleManager;

#[tokio::test]
async fn metadata_fetch_parses_package_url_and_version() {
    let server = MockServer::start_async().await;

    let metadata = serde_json::json!({
        "version": "2026.02.15",
        "package": {
            "url": format!("{}/blob/models.zip", server.base_url()),
            "filename": "models.zip"
        }
    });

    let mock = server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/downloads/models")
                .header("x-api-key", "test-key");
            then.status(200)
                .header("content-type", "application/json")
                .json_body(metadata);
        })
        .await;

    let client = reqwest::Client::new();
    let result = ModelBundleManager::fetch_metadata_from_endpoint(
        &client,
        &format!("{}/downloads/models", server.base_url()),
        "test-key",
        None,
        None,
    )
    .await
    .expect("metadata should parse");

    mock.assert_async().await;
    assert_eq!(result.version, "2026.02.15");
    assert!(result.package.url.ends_with("/blob/models.zip"));
}
