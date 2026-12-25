#![cfg(not(target_arch = "wasm32"))]

use super::{get_client, new_id};
use serde_json::json;
use typesense::{
    ApiError, Client, Error, ExponentialBackoff,
    legacy::apis::nl_search_models_api::{CreateNlSearchModelError, RetrieveNlSearchModelError},
    models::NlSearchModelCreateSchema,
};
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{method, path},
};

#[tokio::test]
async fn list_models_on_live_server() {
    let models = get_client().nl_search_models().retrieve().await.unwrap();
    // The server may already contain models from other tests.
    for model in models {
        assert!(!model.id.is_empty());
    }
}

#[tokio::test]
async fn retrieve_missing_model_returns_404() {
    let id = new_id("missing_nl_model");
    let err = get_client()
        .nl_search_model(&id)
        .retrieve()
        .await
        .unwrap_err();
    let Error::Api(ApiError::ResponseError(response)) = err else {
        panic!("Expected a Typesense response error, got {err:?}");
    };
    assert_eq!(response.status.as_u16(), 404);
    assert!(matches!(
        response.entity,
        Some(RetrieveNlSearchModelError::Status404(_))
    ));
}

#[tokio::test]
async fn create_model_rejects_invalid_max_bytes() {
    // Typesense checks max_bytes before attempting provider validation.
    let schema = NlSearchModelCreateSchema {
        model_name: Some("openai/gpt-4".into()),
        max_bytes: Some(0),
        ..Default::default()
    };
    let err = get_client()
        .nl_search_models()
        .create(schema)
        .await
        .unwrap_err();
    let Error::Api(ApiError::ResponseError(response)) = err else {
        panic!("Expected a Typesense response error, got {err:?}");
    };
    assert_eq!(response.status.as_u16(), 400);
    let Some(CreateNlSearchModelError::Status400(error)) = response.entity else {
        panic!("Expected a validation error, got {}", response.content);
    };
    assert!(error.message.contains("max_bytes"), "{}", error.message);
}

fn client(server: &MockServer) -> Client {
    Client::builder()
        .nodes(vec![server.uri()])
        .api_key("test")
        .retry_policy(ExponentialBackoff::builder().build_with_max_retries(0))
        .build()
        .unwrap()
}

#[tokio::test]
async fn list_nl_search_models() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/nl_search_models"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([{"id":"books"}])))
        .expect(1)
        .mount(&server)
        .await;

    let result = client(&server).nl_search_models().retrieve().await.unwrap();
    assert_eq!(result[0].id, "books");
}

#[tokio::test]
async fn create_nl_search_model() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/nl_search_models"))
        .and(wiremock::matchers::body_json(
            json!({"model_name": "openai/gpt-4", "api_key": "test-key", "max_bytes": 4096}),
        ))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({
            "id": "books", "model_name": "openai/gpt-4", "max_bytes": 4096
        })))
        .expect(1)
        .mount(&server)
        .await;

    let result = client(&server)
        .nl_search_models()
        .create(NlSearchModelCreateSchema {
            model_name: Some("openai/gpt-4".into()),
            api_key: Some("test-key".into()),
            max_bytes: Some(4096),
            ..Default::default()
        })
        .await
        .unwrap();
    assert_eq!(result.id, "books");
}

#[tokio::test]
async fn retrieve_nl_search_model() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/nl_search_models/books"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({"id":"books","max_bytes":512})),
        )
        .expect(1)
        .mount(&server)
        .await;

    let result = client(&server)
        .nl_search_model("books")
        .retrieve()
        .await
        .unwrap();
    assert_eq!(result.max_bytes, Some(512));
}

#[tokio::test]
async fn update_nl_search_model() {
    let server = MockServer::start().await;
    Mock::given(method("PUT"))
        .and(path("/nl_search_models/books"))
        .and(wiremock::matchers::body_json(json!({"max_bytes":1024})))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({"id":"books","max_bytes":1024})),
        )
        .expect(1)
        .mount(&server)
        .await;

    let result = client(&server)
        .nl_search_model("books")
        .update(typesense::models::NlSearchModelUpdateSchema {
            max_bytes: Some(1024),
            ..Default::default()
        })
        .await
        .unwrap();
    assert_eq!(result.max_bytes, Some(1024));
}

#[tokio::test]
async fn delete_nl_search_model() {
    let server = MockServer::start().await;
    Mock::given(method("DELETE"))
        .and(path("/nl_search_models/books"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"id":"books"})))
        .expect(1)
        .mount(&server)
        .await;

    let result = client(&server)
        .nl_search_model("books")
        .delete()
        .await
        .unwrap();
    assert_eq!(result.id, "books");
}
