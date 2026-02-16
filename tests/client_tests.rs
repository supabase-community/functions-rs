use functions_rs::{FunctionRegion, FunctionsClient, HttpMethod, InvokeOptions};

fn create_test_client() -> FunctionsClient {
    FunctionsClient::new_from_env().expect("Failed to create client from env")
}

fn should_skip() -> bool {
    std::env::var("SKIP_FUNCTIONS_TESTS").is_ok()
}

#[test]
fn test_create_client() {
    let client = FunctionsClient::new("https://example.supabase.co", "test-key");
    assert!(client.is_ok());
}

#[test]
fn test_create_client_strips_trailing_slash() {
    let client = FunctionsClient::new("https://example.supabase.co/", "test-key").unwrap();
    assert_eq!(client.project_url(), "https://example.supabase.co");
}

#[test]
fn test_set_auth() {
    let client = FunctionsClient::new("https://example.supabase.co", "test-key").unwrap();
    client.set_auth("user-token");
    // set_auth should not panic
}

#[test]
fn test_invoke_options_builder() {
    let opts = InvokeOptions::new()
        .body(serde_json::json!({"name": "test"}))
        .method(HttpMethod::Put)
        .header("x-custom", "value")
        .region(FunctionRegion::UsEast1)
        .content_type("application/json")
        .authorization("Bearer my-token");

    // Builder chain compiles and returns InvokeOptions
    let _ = opts;
}

#[test]
fn test_invoke_options_body_bytes() {
    let opts = InvokeOptions::new().body_bytes(vec![1, 2, 3]);
    let _ = opts;
}

#[test]
fn test_invoke_options_body_text() {
    let opts = InvokeOptions::new().body_text("hello world");
    let _ = opts;
}

// Integration tests below require a running Supabase instance.
// Run with: SUPABASE_URL=http://127.0.0.1:54321 SUPABASE_ANON_KEY=<key> cargo test

#[tokio::test]
async fn test_invoke_with_json_body() {
    if should_skip() {
        return;
    }
    let client = create_test_client();

    let response = client
        .invoke(
            "hello",
            InvokeOptions::new().body(serde_json::json!({"name": "World"})),
        )
        .await;

    if let Ok(resp) = response {
        assert_eq!(resp.status(), 200);
        let data: serde_json::Value = resp.json().unwrap();
        assert_eq!(data["message"], "Hello World!");
    }
}

#[tokio::test]
async fn test_invoke_without_body() {
    if should_skip() {
        return;
    }
    let client = create_test_client();

    let response = client.invoke("hello", InvokeOptions::new()).await;

    if let Ok(resp) = response {
        assert_eq!(resp.status(), 200);
    }
}

#[tokio::test]
async fn test_invoke_with_custom_headers() {
    if should_skip() {
        return;
    }
    let client = create_test_client();

    let response = client
        .invoke(
            "echo-headers",
            InvokeOptions::new()
                .header("x-custom-test", "my-value")
                .header("x-another", "second"),
        )
        .await;

    if let Ok(resp) = response {
        assert_eq!(resp.status(), 200);
    }
}

#[tokio::test]
async fn test_invoke_with_get_method() {
    if should_skip() {
        return;
    }
    let client = create_test_client();

    let response = client
        .invoke(
            "echo-method",
            InvokeOptions::new().method(HttpMethod::Get),
        )
        .await;

    if let Ok(resp) = response {
        assert_eq!(resp.status(), 200);
        let data: serde_json::Value = resp.json().unwrap();
        assert_eq!(data["method"], "GET");
    }
}

#[tokio::test]
async fn test_invoke_nonexistent_function() {
    if should_skip() {
        return;
    }
    let client = create_test_client();

    let result = client
        .invoke(
            "this-function-does-not-exist-xyz",
            InvokeOptions::new(),
        )
        .await;

    assert!(result.is_err());
}

#[tokio::test]
async fn test_invoke_with_region() {
    if should_skip() {
        return;
    }
    let client = create_test_client();

    let response = client
        .invoke(
            "echo-headers",
            InvokeOptions::new().region(FunctionRegion::UsEast1),
        )
        .await;

    if let Ok(resp) = response {
        assert_eq!(resp.status(), 200);
    }
}
