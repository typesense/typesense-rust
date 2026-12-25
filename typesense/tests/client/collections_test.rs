use typesense::models::{
    CollectionSchema, CollectionUpdateSchema, Field, GetCollectionsParameters,
};

use super::{get_client, new_id};

async fn logic_test_collections_and_collection_lifecycle() {
    let client = get_client();
    let collection_name = new_id("products");

    // --- 1. Create a Collection (via `collections`) ---
    let schema = CollectionSchema {
        name: collection_name.as_str().into(),
        fields: vec![
            Field {
                name: "name".into(),
                r#type: "string".into(),
                ..Default::default()
            },
            Field {
                name: "price".into(),
                r#type: "int32".into(),
                ..Default::default()
            },
        ],
        ..Default::default()
    };

    let create_result = client.collections().create(schema).await;
    assert!(create_result.is_ok(), "Failed to create collection");
    let created_collection = create_result.unwrap();
    assert_eq!(created_collection.name, collection_name);

    // --- 2. Retrieve the specific Collection (via `collection`) ---
    let retrieve_one_result = client
        .collection_schemaless(&collection_name)
        .retrieve()
        .await;
    assert!(
        retrieve_one_result.is_ok(),
        "Failed to retrieve the newly created collection."
    );
    let retrieved_collection = retrieve_one_result.unwrap();
    assert_eq!(retrieved_collection.name, collection_name);
    assert_eq!(retrieved_collection.fields.len(), 2);

    // --- 3. Retrieve all collections (via `collections`) ---
    let retrieve_all_result = client
        .collections()
        .retrieve(GetCollectionsParameters::default())
        .await;
    assert!(
        retrieve_all_result.is_ok(),
        "Failed to retrieve the list of collections."
    );
    let all_collections = retrieve_all_result.unwrap();

    // --- 4. Find our specific collection within the list ---
    let our_collection = all_collections.iter().find(|c| c.name == collection_name);
    assert!(
        our_collection.is_some(),
        "The newly created collection was not found in the list."
    );

    // --- 5. Update the Collection to add and drop a field (via `collection`) ---
    let update_schema = CollectionUpdateSchema {
        fields: Some(vec![
            // Add a new field
            Field {
                name: "description".into(),
                r#type: "string".into(),
                optional: Some(true),
                ..Default::default()
            },
            // Drop an existing field
            Field {
                name: "price".into(),
                drop: Some(true),
                ..Default::default()
            },
        ]),
        ..Default::default()
    };

    let update_result = client
        .collection_schemaless(&collection_name)
        .update(update_schema)
        .await;
    assert!(update_result.is_ok(), "Failed to update collection");

    // The update response contains the fields that were modified
    let updated_fields_response = update_result.unwrap();
    assert_eq!(
        updated_fields_response.fields.as_deref().map(<[_]>::len),
        Some(2),
        "The update response should contain the two modified fields."
    );

    // --- 6. Verify the update by retrieving the full schema again ---
    let retrieve_after_update_result = client
        .collection_schemaless(&collection_name)
        .retrieve()
        .await;
    let retrieved_after_update = retrieve_after_update_result.unwrap();

    // Initial fields: name, price. Update: +description, -price. Final fields: name, description.
    assert_eq!(
        retrieved_after_update.fields.len(),
        2,
        "The number of fields should be 2 after the update."
    );
    assert!(
        retrieved_after_update
            .fields
            .iter()
            .any(|f| f.name == "name"),
        "The 'name' field should still exist."
    );
    assert!(
        retrieved_after_update
            .fields
            .iter()
            .any(|f| f.name == "description"),
        "The 'description' field should have been added."
    );
    assert!(
        !retrieved_after_update
            .fields
            .iter()
            .any(|f| f.name == "price"),
        "The 'price' field should have been dropped."
    );

    // --- 7. Delete the Collection (via `collection`) ---
    let delete_result = client
        .collection_schemaless(&collection_name)
        .delete()
        .await;
    assert!(delete_result.is_ok(), "Failed to delete collection");

    // --- 8. Verify Deletion ---
    let get_after_delete_result = client
        .collection_schemaless(&collection_name)
        .retrieve()
        .await;
    assert!(
        get_after_delete_result.is_err(),
        "Collection should not exist after deletion"
    );
}

async fn logic_test_clone_collection() {
    let client = get_client();
    let source_name = new_id("books");
    let source = client.collection_schemaless(&source_name);
    let schema = CollectionSchema::new(
        source_name.as_str().into(),
        vec![Field::new("title".into(), "string".into())],
    );
    client.collections().create(schema).await.unwrap();

    let book = serde_json::json!({"id": "1", "title": "Dune"});
    source
        .documents()
        .import_jsonl(book.to_string(), Default::default())
        .await
        .unwrap();
    let original = source.retrieve().await.unwrap();
    assert_eq!(original.num_documents, 1);

    for copy_documents in [false, true] {
        let target_name = new_id("books_clone");
        let cloned = source.clone_to(&target_name, copy_documents).await.unwrap();
        assert_eq!(cloned.name, target_name);

        let target = client.collection_schemaless(&target_name);
        let info = target.retrieve().await.unwrap();
        assert_eq!(info.fields, original.fields);
        assert_eq!(info.num_documents, i64::from(copy_documents));
        if copy_documents {
            assert_eq!(target.document("1").retrieve().await.unwrap(), book);
        }
        target.delete().await.unwrap();
    }

    assert_eq!(source.retrieve().await.unwrap(), original);
    assert_eq!(source.document("1").retrieve().await.unwrap(), book);
    source.delete().await.unwrap();
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tokio_test {
    use super::*;

    #[tokio::test]
    async fn test_clone_collection() {
        logic_test_clone_collection().await;
    }

    #[tokio::test]
    async fn test_collections_and_collection_lifecycle() {
        logic_test_collections_and_collection_lifecycle().await;
    }
}

#[cfg(all(test, target_arch = "wasm32"))]
mod wasm_test {
    use super::*;
    use wasm_bindgen_test::wasm_bindgen_test;

    wasm_bindgen_test::wasm_bindgen_test_configure!(run_in_browser);

    #[wasm_bindgen_test]
    async fn test_clone_collection() {
        console_error_panic_hook::set_once();
        logic_test_clone_collection().await;
    }

    #[wasm_bindgen_test]
    async fn test_collections_and_collection_lifecycle() {
        console_error_panic_hook::set_once();
        logic_test_collections_and_collection_lifecycle().await;
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod clone_tests {
    use serde_json::json;
    use typesense::{Client, ExponentialBackoff};
    use wiremock::{
        Mock, MockServer, ResponseTemplate,
        matchers::{body_partial_json, method, path, query_param, query_param_is_missing},
    };

    fn client(server: &MockServer) -> Client {
        Client::builder()
            .nodes(vec![server.uri()])
            .api_key("test")
            .retry_policy(ExponentialBackoff::builder().build_with_max_retries(0))
            .build()
            .unwrap()
    }

    #[tokio::test]
    async fn clone_collection() {
        let server = MockServer::start().await;
        let client = client(&server);
        let source = client.collection_schemaless("books & magazines");

        for (name, copy_documents) in [("schema_only", false), ("with_documents", true)] {
            let request = Mock::given(method("POST"))
                .and(path("/collections"))
                .and(query_param("src_name", "books & magazines"))
                .and(body_partial_json(json!({"name": name})));
            let request = if copy_documents {
                request.and(query_param("copy_documents", "true"))
            } else {
                request.and(query_param_is_missing("copy_documents"))
            };
            request
                .respond_with(ResponseTemplate::new(201).set_body_json(json!({
                    "name": name, "fields": [], "created_at": 1, "num_documents": 0
                })))
                .expect(1)
                .mount(&server)
                .await;

            let cloned = source.clone_to(name, copy_documents).await.unwrap();
            assert_eq!(cloned.name, name);
        }
    }
}
