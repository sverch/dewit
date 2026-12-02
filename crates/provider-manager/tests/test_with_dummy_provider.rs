use std::{collections::HashMap, path::PathBuf};

use provider_api::ResourceSpec;
use provider_manager::{FullyQualifiedResource, LoadedProvider, ProviderConfig, ProviderRegistry};
use serde_json::json;
use uuid::Uuid;

#[tokio::test]
async fn test_dummy_provider_crud() {
    let bin_path = env!("CARGO_BIN_EXE_dummy_provider");
    let provider = LoadedProvider::load(bin_path).await.unwrap();
    let (id, _state) = provider
        .client()
        .create(
            "dummy".to_string(),
            Uuid::new_v4(),
            ResourceSpec(json!({
                "name": "foo",
                "value": "bar",
            })),
        )
        .await
        .expect("created");
    let state = provider
        .client()
        .read("dummy".to_string(), id.clone())
        .await
        .expect("read");
    assert_eq!(state.0, json!({ "name": "foo", "value": "bar" }));
    provider
        .client()
        .delete("dummy".to_string(), id.clone())
        .await
        .expect("delete");
    let result = provider.client().read("dummy".to_string(), id).await;
    assert!(result.is_err());
}

#[tokio::test]
async fn test_provider_registry() {
    let bin_path = env!("CARGO_BIN_EXE_dummy_provider");
    let mut providers = HashMap::new();
    providers.insert("dummy1".to_string(), PathBuf::from(bin_path));
    providers.insert("dummy2".to_string(), PathBuf::from(bin_path));
    let config = ProviderConfig { providers };
    let dummy1 = FullyQualifiedResource {
        provider: "dummy1".to_string(),
        name: "dummy".to_string(),
    };
    let dummy2 = FullyQualifiedResource {
        provider: "dummy2".to_string(),
        name: "dummy".to_string(),
    };
    let provider_registry = ProviderRegistry::load_all(config).await.unwrap();
    for resource in [&dummy1, &dummy2].into_iter() {
        let (id, _state) = provider_registry
            .create(
                resource,
                Uuid::new_v4(),
                ResourceSpec(json!({
                    "name": "foo",
                    "value": "bar",
                })),
            )
            .await
            .expect("created");
        let state = provider_registry
            .read(resource, id.clone())
            .await
            .expect("read");
        assert_eq!(state.0, json!({ "name": "foo", "value": "bar" }));
        provider_registry
            .delete(resource, id.clone())
            .await
            .expect("delete");
        let result = provider_registry.read(resource, id).await;
        assert!(result.is_err());
    }

    // Verify dummy1 and dummy2 are independent
    let (id, _state) = provider_registry
        .create(
            &dummy1,
            Uuid::new_v4(),
            ResourceSpec(json!({
                "name": "foo",
                "value": "bar",
            })),
        )
        .await
        .expect("created");
    let result = provider_registry.read(&dummy2, id).await;
    assert!(result.is_err());
}
