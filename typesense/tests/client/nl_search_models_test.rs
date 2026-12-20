#![cfg(not(target_arch = "wasm32"))]

use serde_json::json;
use typesense::{Client, ExponentialBackoff};
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{method, path},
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
            json!({"model_name":"openai/gpt-4"}),
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"id":"books"})))
        .expect(1)
        .mount(&server)
        .await;

    let result = client(&server)
        .nl_search_models()
        .create(typesense::models::NlSearchModelCreateSchema {
            model_name: Some("openai/gpt-4".into()),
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
