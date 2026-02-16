# functions-rs

[![Crate](https://img.shields.io/crates/v/functions-rs.svg)](https://crates.io/crates/functions-rs)
[![API](https://docs.rs/functions-rs/badge.svg)](https://docs.rs/functions-rs)
[![License](https://img.shields.io/crates/l/functions-rs.svg)](#license)

Rust client library to interact with [Supabase Edge Functions](https://supabase.com/docs/guides/functions).

## Installation

```bash
cargo add functions-rs
```

## Usage

### Basic example

```rust,no_run
use functions_rs::{FunctionsClient, InvokeOptions};
use serde_json::json;

#[tokio::main]
async fn main() -> Result<(), functions_rs::Error> {
    let client = FunctionsClient::new(
        "https://your-project.supabase.co",
        "your-anon-key",
    )?;

    let response = client
        .invoke("hello", InvokeOptions::new().body(json!({"name": "World"})))
        .await?;

    let data: serde_json::Value = response.json()?;
    println!("{}", data["message"]); // "Hello World!"
    Ok(())
}
```

### Create client from environment variables

Set `SUPABASE_URL` and `SUPABASE_ANON_KEY`, then:

```rust,no_run
use functions_rs::FunctionsClient;

let client = FunctionsClient::new_from_env()?;
```

### Invoke with a specific HTTP method

```rust,no_run
use functions_rs::{FunctionsClient, InvokeOptions, HttpMethod};

# async fn example() -> Result<(), functions_rs::Error> {
let client = FunctionsClient::new("https://your-project.supabase.co", "your-key")?;

let response = client
    .invoke("my-function", InvokeOptions::new().method(HttpMethod::Get))
    .await?;
# Ok(())
# }
```

### Set user auth token

When invoking functions on behalf of a logged-in user, pass their JWT:

```rust,no_run
use functions_rs::FunctionsClient;

let client = FunctionsClient::new("https://your-project.supabase.co", "your-key")?;

// All subsequent invocations will use this token
client.set_auth("user-access-token");
```

### Custom headers and region

```rust,no_run
use functions_rs::{FunctionsClient, InvokeOptions, FunctionRegion};
use serde_json::json;

# async fn example() -> Result<(), functions_rs::Error> {
let client = FunctionsClient::new("https://your-project.supabase.co", "your-key")?;

let response = client
    .invoke(
        "my-function",
        InvokeOptions::new()
            .body(json!({"data": "value"}))
            .header("x-custom-header", "custom-value")
            .region(FunctionRegion::UsEast1),
    )
    .await?;
# Ok(())
# }
```

### Binary and text bodies

```rust,no_run
use functions_rs::{FunctionsClient, InvokeOptions};

# async fn example() -> Result<(), functions_rs::Error> {
let client = FunctionsClient::new("https://your-project.supabase.co", "your-key")?;

// Send raw bytes
let bytes_response = client
    .invoke("process", InvokeOptions::new().body_bytes(vec![0, 1, 2, 3]))
    .await?;

// Send plain text
let text_response = client
    .invoke("echo", InvokeOptions::new().body_text("Hello!"))
    .await?;
# Ok(())
# }
```

## Features

- [x] Invoke Edge Functions (POST, GET, PUT, PATCH, DELETE)
- [x] JSON, binary, and text request bodies
- [x] Custom headers per invocation
- [x] Region selection (17 regions + `Any`)
- [x] User auth token forwarding (`set_auth`)
- [x] Environment-based client creation
- [x] Typed JSON response deserialization
- [x] Raw bytes and text response access

## Contributing

Contributions are welcome! Feel free to create an issue or submit a pull request.

## License

Licensed under the Apache License, Version 2.0. See [LICENSE](LICENSE) for details.
