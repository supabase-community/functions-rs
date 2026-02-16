use std::collections::HashMap;
use std::env;
use std::sync::{Arc, RwLock};

use reqwest::header::{HeaderMap, HeaderName, HeaderValue, AUTHORIZATION, CONTENT_TYPE};
use serde::Deserialize;

use crate::errors::Error;
use crate::models::*;

/// Error response format from Supabase Edge Functions.
#[derive(Debug, Deserialize)]
struct ApiErrorResponse {
    #[serde(default)]
    error: Option<String>,
    #[serde(default)]
    message: Option<String>,
}

impl ApiErrorResponse {
    fn error_message(&self) -> String {
        self.message
            .as_deref()
            .or(self.error.as_deref())
            .unwrap_or("Unknown error")
            .to_string()
    }
}

/// HTTP client for invoking Supabase Edge Functions.
///
/// Communicates with Edge Functions at `{project_url}/functions/v1/{function_name}`.
///
/// # Example
/// ```rust,no_run
/// use functions_rs::{FunctionsClient, InvokeOptions};
/// use serde_json::json;
///
/// # async fn example() -> Result<(), functions_rs::Error> {
/// let client = FunctionsClient::new(
///     "https://your-project.supabase.co",
///     "your-anon-key",
/// )?;
///
/// let response = client
///     .invoke("hello", InvokeOptions::new().body(json!({"name": "World"})))
///     .await?;
///
/// let data: serde_json::Value = response.json()?;
/// println!("{}", data["message"]);
/// # Ok(())
/// # }
/// ```
#[derive(Debug, Clone)]
pub struct FunctionsClient {
    http: reqwest::Client,
    project_url: String,
    api_key: String,
    auth_override: Arc<RwLock<Option<String>>>,
}

impl FunctionsClient {
    /// Create a new `FunctionsClient` with the given Supabase project URL and API key.
    ///
    /// The project URL should be the root Supabase URL
    /// (e.g., `https://your-project.supabase.co`).
    pub fn new(project_url: &str, api_key: &str) -> Result<Self, Error> {
        let project_url = project_url.trim_end_matches('/').to_string();

        let mut default_headers = HeaderMap::new();
        default_headers.insert("apikey", HeaderValue::from_str(api_key)?);
        default_headers.insert(
            AUTHORIZATION,
            HeaderValue::from_str(&format!("Bearer {}", api_key))?,
        );

        let http = reqwest::Client::builder()
            .default_headers(default_headers)
            .build()?;

        Ok(Self {
            http,
            project_url,
            api_key: api_key.to_string(),
            auth_override: Arc::new(RwLock::new(None)),
        })
    }

    /// Create a new `FunctionsClient` from environment variables.
    ///
    /// Reads `SUPABASE_URL` and `SUPABASE_ANON_KEY` from the environment.
    pub fn new_from_env() -> Result<Self, Error> {
        let project_url = env::var("SUPABASE_URL")?;
        let api_key = env::var("SUPABASE_ANON_KEY")?;
        Self::new(&project_url, &api_key)
    }

    /// Get the project URL.
    pub fn project_url(&self) -> &str {
        &self.project_url
    }

    /// Get the API key used by this client.
    pub fn api_key(&self) -> &str {
        &self.api_key
    }

    /// Update the default auth token for all subsequent invocations.
    ///
    /// This is used when you want to invoke functions on behalf of a logged-in user.
    /// Pass the user's access token to send `Authorization: Bearer <token>`.
    ///
    /// Per-request authorization (via [`InvokeOptions::authorization`]) takes precedence.
    pub fn set_auth(&self, token: &str) {
        let mut auth = self.auth_override.write().unwrap();
        *auth = Some(token.to_string());
    }

    /// Invoke a Supabase Edge Function by name.
    ///
    /// # Arguments
    /// * `function_name` - The name of the deployed Edge Function.
    /// * `options` - Invocation options (body, method, headers, region, etc.).
    ///
    /// # Errors
    /// * [`Error::RelayError`] if Supabase infrastructure returned an error
    ///   (indicated by the `x-relay-error: true` response header).
    /// * [`Error::FunctionsError`] if the function returned a non-2xx status.
    /// * [`Error::RequestError`] on network failure.
    pub async fn invoke(
        &self,
        function_name: &str,
        options: InvokeOptions,
    ) -> Result<FunctionResponse, Error> {
        let url = format!("{}/functions/v1/{}", self.project_url, function_name);

        // Build the request with the specified HTTP method
        let mut request = match options.method {
            HttpMethod::Get => self.http.get(&url),
            HttpMethod::Post => self.http.post(&url),
            HttpMethod::Put => self.http.put(&url),
            HttpMethod::Patch => self.http.patch(&url),
            HttpMethod::Delete => self.http.delete(&url),
            HttpMethod::Options => self.http.request(reqwest::Method::OPTIONS, &url),
            HttpMethod::Head => self.http.head(&url),
        };

        // Authorization priority: per-request > client set_auth > default headers
        if let Some(ref auth) = options.authorization {
            request = request.header(AUTHORIZATION, HeaderValue::from_str(auth)?);
        } else if let Some(ref token) = *self.auth_override.read().unwrap() {
            request = request.header(
                AUTHORIZATION,
                HeaderValue::from_str(&format!("Bearer {}", token))?,
            );
        }

        // Set region header if specified
        if let Some(ref region) = options.region {
            request = request.header("x-region", region.to_string());
        }

        // Add custom headers
        for (key, value) in &options.headers {
            let header_name = HeaderName::from_bytes(key.as_bytes()).map_err(|e| {
                Error::UrlParseError {
                    message: format!("Invalid header name '{}': {}", key, e),
                }
            })?;
            let header_value = HeaderValue::from_str(value)?;
            request = request.header(header_name, header_value);
        }

        // Set Content-Type and body
        match options.body {
            InvokeBody::Json(value) => {
                let ct = options.content_type.as_deref().unwrap_or("application/json");
                request = request
                    .header(CONTENT_TYPE, ct)
                    .body(serde_json::to_vec(&value)?);
            }
            InvokeBody::Bytes(bytes) => {
                let ct = options
                    .content_type
                    .as_deref()
                    .unwrap_or("application/octet-stream");
                request = request.header(CONTENT_TYPE, ct).body(bytes);
            }
            InvokeBody::Text(text) => {
                let ct = options.content_type.as_deref().unwrap_or("text/plain");
                request = request.header(CONTENT_TYPE, ct).body(text);
            }
            InvokeBody::None => {
                if let Some(ct) = options.content_type {
                    request = request.header(CONTENT_TYPE, ct);
                }
            }
        }

        // Send the request
        let response = request.send().await?;

        // Check for relay errors
        let status = response.status();
        let is_relay_error = response
            .headers()
            .get("x-relay-error")
            .and_then(|v| v.to_str().ok())
            .map(|v| v == "true")
            .unwrap_or(false);

        // Collect response headers
        let mut resp_headers = HashMap::new();
        for (name, value) in response.headers() {
            if let Ok(v) = value.to_str() {
                resp_headers.insert(name.as_str().to_string(), v.to_string());
            }
        }

        // Read response body
        let body = response.bytes().await?.to_vec();

        // Handle relay errors
        if is_relay_error {
            let message = parse_error_message(&body);
            return Err(Error::RelayError {
                status,
                message,
            });
        }

        // Handle HTTP errors
        if status.is_client_error() || status.is_server_error() {
            let message = parse_error_message(&body);
            return Err(Error::FunctionsError {
                status,
                message,
            });
        }

        Ok(FunctionResponse::new(
            status.as_u16(),
            resp_headers,
            body,
        ))
    }
}

/// Try to extract an error message from the response body.
///
/// Attempts JSON parsing first, then falls back to the raw body as a string.
fn parse_error_message(body: &[u8]) -> String {
    if let Ok(api_err) = serde_json::from_slice::<ApiErrorResponse>(body) {
        return api_err.error_message();
    }
    String::from_utf8_lossy(body).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn client_new_ok() {
        let client = FunctionsClient::new("https://example.supabase.co", "test-key");
        assert!(client.is_ok());
    }

    #[test]
    fn client_new_trailing_slash() {
        let client = FunctionsClient::new("https://example.supabase.co/", "test-key").unwrap();
        assert_eq!(client.project_url(), "https://example.supabase.co");
    }

    #[test]
    fn client_api_key() {
        let client = FunctionsClient::new("https://example.supabase.co", "my-key").unwrap();
        assert_eq!(client.api_key(), "my-key");
    }

    #[test]
    fn set_auth_updates_override() {
        let client = FunctionsClient::new("https://example.supabase.co", "test-key").unwrap();
        assert!(client.auth_override.read().unwrap().is_none());
        client.set_auth("new-token");
        assert_eq!(
            client.auth_override.read().unwrap().as_deref(),
            Some("new-token")
        );
    }

    #[test]
    fn set_auth_clone_shares_state() {
        let client = FunctionsClient::new("https://example.supabase.co", "test-key").unwrap();
        let clone = client.clone();
        client.set_auth("shared-token");
        assert_eq!(
            clone.auth_override.read().unwrap().as_deref(),
            Some("shared-token")
        );
    }

    #[test]
    fn parse_error_message_json() {
        let body = br#"{"message":"Function not found"}"#;
        assert_eq!(parse_error_message(body), "Function not found");
    }

    #[test]
    fn parse_error_message_plain_text() {
        let body = b"Something went wrong";
        assert_eq!(parse_error_message(body), "Something went wrong");
    }

    #[test]
    fn parse_error_message_json_error_field() {
        let body = br#"{"error":"not_found"}"#;
        assert_eq!(parse_error_message(body), "not_found");
    }

    #[test]
    fn parse_error_message_empty_json() {
        let body = br#"{}"#;
        assert_eq!(parse_error_message(body), "Unknown error");
    }
}
