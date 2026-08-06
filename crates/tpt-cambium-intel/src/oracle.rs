// SPDX-License-Identifier: MIT OR Apache-2.0
//! ORACLE — client to an OpenAI-compatible local inference server.
//!
//! ORACLE talks to `/v1/chat/completions` over HTTP. It is intentionally
//! server-agnostic: point `base_url` at mistral.rs, Ollama, or llama.cpp's
//! llama-server. It carries no weights itself; the brain fetches those
//! out-of-band (see `docs/MODEL_FETCH.md`).

use anyhow::{Context, Result};
use reqwest::Client;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug)]
pub struct OracleConfig {
    /// Base URL of the OpenAI-compatible server, e.g. `http://localhost:1234/v1`.
    pub base_url: String,
    /// Model name as advertised by the server's `/v1/models`.
    pub model: String,
    /// Optional bearer token (most local servers accept `None`).
    pub api_key: Option<String>,
    /// Sampling temperature.
    pub temperature: f32,
    /// Upper bound on generated tokens.
    pub max_tokens: u32,
}

impl Default for OracleConfig {
    fn default() -> Self {
        OracleConfig {
            base_url: "http://localhost:1234/v1".to_string(),
            model: "local-model".to_string(),
            api_key: None,
            temperature: 0.7,
            max_tokens: 1024,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Message {
    pub role: String,
    pub content: String,
}

impl Message {
    pub fn system(content: impl Into<String>) -> Self {
        Message {
            role: "system".into(),
            content: content.into(),
        }
    }
    pub fn user(content: impl Into<String>) -> Self {
        Message {
            role: "user".into(),
            content: content.into(),
        }
    }
    pub fn assistant(content: impl Into<String>) -> Self {
        Message {
            role: "assistant".into(),
            content: content.into(),
        }
    }
}

#[derive(Serialize)]
struct ChatRequest {
    model: String,
    messages: Vec<Message>,
    temperature: f32,
    max_tokens: u32,
    stream: bool,
}

#[derive(Deserialize)]
struct ChatResponse {
    choices: Vec<Choice>,
}

#[derive(Deserialize)]
struct Choice {
    message: Message,
}

pub struct Oracle {
    client: Client,
    config: OracleConfig,
}

impl Oracle {
    pub fn new(config: OracleConfig) -> Self {
        Oracle {
            client: Client::new(),
            config,
        }
    }

    pub fn config(&self) -> &OracleConfig {
        &self.config
    }

    /// Single-turn question; wraps the prompt in a user message.
    pub async fn ask(&self, prompt: &str) -> Result<String> {
        self.chat(&[Message::user(prompt)]).await
    }

    /// Multi-turn chat completion.
    pub async fn chat(&self, messages: &[Message]) -> Result<String> {
        let req = ChatRequest {
            model: self.config.model.clone(),
            messages: messages.to_vec(),
            temperature: self.config.temperature,
            max_tokens: self.config.max_tokens,
            stream: false,
        };
        let mut builder = self
            .client
            .post(format!("{}/chat/completions", self.config.base_url))
            .json(&req);
        if let Some(key) = &self.config.api_key {
            builder = builder.bearer_auth(key);
        }
        let resp = builder
            .send()
            .await
            .context("ORACLE request failed (is the local inference server up?)")?
            .error_for_status()
            .context("ORACLE server returned an error")?;
        let body: ChatResponse = resp.json().await.context("ORACLE response parse failed")?;
        body.choices
            .into_iter()
            .next()
            .map(|c| c.message.content)
            .context("ORACLE returned no choices")
    }

    /// Lightweight reachability check via `/v1/models`.
    pub async fn health(&self) -> Result<bool> {
        let mut builder = self.client.get(format!("{}/models", self.config.base_url));
        if let Some(key) = &self.config.api_key {
            builder = builder.bearer_auth(key);
        }
        Ok(builder
            .send()
            .await
            .map(|r| r.status().is_success())
            .unwrap_or(false))
    }
}
