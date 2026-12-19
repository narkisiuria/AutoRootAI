#![allow(unused_parens)]
#![allow(unused_must_use)]
#[allow(non_snake_case)]
use reqwest::Client;
use serde_json::Value;
use std::error::Error;

pub async fn ask_grok(sys_prompt: &str, user_content: &str) -> Result<String, Box<dyn Error>> {
    dotenv::dotenv().ok();
    let keys: Vec<String> = vec![
        std::env::var("GROQ_API_KEY").unwrap(),
        std::env::var("GROQ_API_KEY2").unwrap(),
        std::env::var("GROQ_API_KEY3").unwrap(),
    ];

    let model: &str = "openai/gpt-oss-20b";

    let call_body = serde_json::json!({
        "model": model,
        "messages": [
            {"role": "system", "content": &sys_prompt},
            {"role": "user", "content": &user_content}
        ],
        "temperature": 0,
        "reasoning_effort": "low" 
    });

    let client = if std::env::var("NO_PROXY").is_ok() {
        Client::new()
    } else {
        Client::builder()
            .proxy(reqwest::Proxy::all("socks5h://127.0.0.1:1080")?)
            .build()?
    };

    let mut last_err: Option<String> = None;

    for (i, key) in keys.iter().enumerate() {
        let response = client
            .post("https://api.groq.com/openai/v1/chat/completions")
            .bearer_auth(key)
            .json(&call_body)
            .send()
            .await?;

        let status = response.status();

        if status == 429 || status == 401 {
            last_err = Some(format!("key index {} failed with status {}", i, status));
            continue; // try next key
        }

        if !status.is_success() {
            // some other real error (500, bad request, etc) - no point rotating keys for this
            return Err(format!("Groq request failed: {}", status).into());
        }

        // success - parse and return
        let response_json: Value = response.json().await?;
        let reply = response_json["choices"][0]["message"]["content"]
            .as_str()
            .unwrap_or("No response content")
            .to_string();

        return Ok(reply);
    }

    // all keys exhausted
    Err(format!("All API keys exhausted. Last error: {:?}", last_err).into())
}