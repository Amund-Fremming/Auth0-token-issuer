use std::env;
use std::io::{self, Write};

use dotenvy::dotenv;
use reqwest::Client;
use serde::Deserialize;
use serde_json::json;

#[tokio::main]
async fn main() {
    let mut username = String::new();
    let mut password = String::new();

    print!("Username: ");
    io::stdout().flush().unwrap();
    io::stdin().read_line(&mut username).unwrap();
    let username = username.trim();

    print!("Password: ");
    io::stdout().flush().unwrap();
    io::stdin().read_line(&mut password).unwrap();
    let password = password.trim();

    let token = get_user_token(&username, &password).await;

    println!("\nAccess token:");
    println!("{}", token.access_token);
    println!("\nExpires in: {} seconds", token.expires_in);
}

#[derive(Deserialize)]
struct AccessToken {
    access_token: String,
    expires_in: u64,
}

fn get_var(key: &str) -> String {
    dotenv().ok();
    env::var(key).unwrap_or_else(|_| panic!("Missing env var {}", key))
}

async fn get_user_token(username: &str, password: &str) -> AccessToken {
    let client = Client::new();
    let url = format!("{}/oauth/token", get_var("AUTH0_DOMAIN"));

    let response = client
        .post(&url)
        .header("content-type", "application/json")
        .json(&json!({
            "grant_type":"password",
            "username": username,
            "password": password,
            "client_id": get_var("TOKEN_RETRIEVER_CLIENT_ID"),
            "client_secret": get_var("TOKEN_RETRIEVER_CLIENT_SECRET"),
            "audience": get_var("AUTH0_AUDIENCE"),
        }))
        .send()
        .await
        .expect("Failed to create user token request to auth0");

    let status = response.status();
    if !status.is_success() {
        let msg = response.text().await.unwrap_or("No error message".into());
        panic!("Failed to get user token from auth0: {}", msg);
    }

    let result: AccessToken = response
        .json()
        .await
        .expect("Failed to deserialize token from auth0");

    result
}
