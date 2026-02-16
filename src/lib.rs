/*!
Rust client library to interact with Supabase Edge Functions.

# Overview

This crate provides a [`FunctionsClient`] for invoking
[Supabase Edge Functions](https://supabase.com/docs/guides/functions) from Rust.

# Usage

```rust,no_run
use functions_rs::{FunctionsClient, InvokeOptions};
use serde_json::json;

# async fn example() -> Result<(), functions_rs::Error> {
let client = FunctionsClient::new(
    "https://your-project.supabase.co",
    "your-anon-key",
)?;

let response = client
    .invoke("hello", InvokeOptions::new().body(json!({"name": "World"})))
    .await?;

let data: serde_json::Value = response.json()?;
println!("{}", data["message"]);
# Ok(())
# }
```
*/

pub mod client;
pub mod errors;
pub mod models;

pub use client::FunctionsClient;
pub use errors::Error;
pub use models::{
    FunctionRegion, FunctionResponse, HttpMethod, InvokeBody, InvokeOptions,
};
