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
