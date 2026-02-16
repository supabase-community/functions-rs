use std::env;

use reqwest::StatusCode;
use thiserror::Error;

/// Error types for Supabase Edge Functions operations.
#[derive(Debug, Error)]
pub enum Error {
    /// The function returned a non-2xx HTTP status.
    #[error("Functions error ({status}): {message}")]
    FunctionsError { status: StatusCode, message: String },
    /// The Supabase relay/infrastructure returned an error (x-relay-error header).
    #[error("Relay error ({status}): {message}")]
    RelayError { status: StatusCode, message: String },
    /// Environment variable is missing or unreadable.
    #[error("Environment Variable Unreadable")]
    InvalidEnvironmentVariable(#[from] env::VarError),
    /// JSON serialization or deserialization failed.
    #[error("Failed to Serialize or Deserialize")]
    SerdeError(#[from] serde_json::error::Error),
    /// An HTTP header value was invalid.
    #[error("Header Value is Invalid")]
    InvalidHeaderValue(#[from] reqwest::header::InvalidHeaderValue),
    /// The HTTP request failed.
    #[error("Failed to send request")]
    RequestError(#[from] reqwest::Error),
    /// A URL could not be parsed.
    #[error("ParseError: {message}")]
    UrlParseError { message: String },
}
