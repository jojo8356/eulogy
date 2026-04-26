use anyhow::{bail, Context, Result};
use serde_json::{json, Value};

use crate::analysis::FileInfo;
use crate::cli::{Provider, Tone};
use crate::git::GitInfo;
use crate::tones;

pub async fn generate(
    provider: Provider,
    model_override: Option<&str>,
    tone: &Tone,
    file: &FileInfo,
    git: &GitInfo,
) -> Result<String> {
    let resolved = if provider == Provider::Auto {
        detect_provider().context(
            "No LLM provider detected. Set ANTHROPIC_API_KEY, OPENAI_API_KEY, GEMINI_API_KEY, MISTRAL_API_KEY, or run Ollama locally (set OLLAMA_HOST or use --provider ollama).",
        )?
    } else {
        provider
    };

    let model = model_override
        .map(String::from)
        .or_else(|| std::env::var("EULOGY_MODEL").ok())
        .unwrap_or_else(|| default_model(resolved).to_string());

    let system = tones::system_prompt(tone);
    let user = build_user_prompt(file, git);

    match resolved {
        Provider::Anthropic => call_anthropic(&model, &system, &user).await,
        Provider::Openai => call_openai_compat(
            "https://api.openai.com/v1/chat/completions",
            "OPENAI_API_KEY",
            &model,
            &system,
            &user,
        )
        .await,
        Provider::Gemini => call_gemini(&model, &system, &user).await,
        Provider::Mistral => call_openai_compat(
            "https://api.mistral.ai/v1/chat/completions",
            "MISTRAL_API_KEY",
            &model,
            &system,
            &user,
        )
        .await,
        Provider::Ollama => call_ollama(&model, &system, &user).await,
        Provider::Auto => unreachable!(),
    }
}

pub fn detect_provider() -> Option<Provider> {
    if std::env::var("ANTHROPIC_API_KEY").is_ok() {
        return Some(Provider::Anthropic);
    }
    if std::env::var("OPENAI_API_KEY").is_ok() {
        return Some(Provider::Openai);
    }
    if std::env::var("GEMINI_API_KEY").is_ok() || std::env::var("GOOGLE_API_KEY").is_ok() {
        return Some(Provider::Gemini);
    }
    if std::env::var("MISTRAL_API_KEY").is_ok() {
        return Some(Provider::Mistral);
    }
    if std::env::var("OLLAMA_HOST").is_ok() {
        return Some(Provider::Ollama);
    }
    None
}

fn default_model(p: Provider) -> &'static str {
    match p {
        Provider::Anthropic => "claude-haiku-4-5",
        Provider::Openai => "gpt-4o-mini",
        Provider::Gemini => "gemini-2.5-flash",
        Provider::Mistral => "mistral-small-latest",
        Provider::Ollama => "llama3.2",
        Provider::Auto => unreachable!(),
    }
}

async fn call_anthropic(model: &str, system: &str, user: &str) -> Result<String> {
    let api_key = std::env::var("ANTHROPIC_API_KEY").context("ANTHROPIC_API_KEY not set")?;

    let body = json!({
        "model": model,
        "max_tokens": 600,
        "system": system,
        "messages": [{"role": "user", "content": user}]
    });

    let client = reqwest::Client::new();
    let resp = client
        .post("https://api.anthropic.com/v1/messages")
        .header("x-api-key", api_key)
        .header("anthropic-version", "2023-06-01")
        .header("content-type", "application/json")
        .json(&body)
        .send()
        .await
        .context("Anthropic API request failed")?;

    let status = resp.status();
    let json: Value = resp.json().await?;
    if !status.is_success() {
        bail!("Anthropic API error ({}): {}", status, json);
    }

    json["content"][0]["text"]
        .as_str()
        .map(|s| s.trim().to_string())
        .context("Unexpected Anthropic response shape")
}

async fn call_openai_compat(
    endpoint: &str,
    key_env: &str,
    model: &str,
    system: &str,
    user: &str,
) -> Result<String> {
    let api_key = std::env::var(key_env).with_context(|| format!("{} not set", key_env))?;

    let body = json!({
        "model": model,
        "max_tokens": 600,
        "messages": [
            {"role": "system", "content": system},
            {"role": "user", "content": user}
        ]
    });

    let client = reqwest::Client::new();
    let resp = client
        .post(endpoint)
        .bearer_auth(api_key)
        .header("content-type", "application/json")
        .json(&body)
        .send()
        .await
        .with_context(|| format!("Request to {} failed", endpoint))?;

    let status = resp.status();
    let json: Value = resp.json().await?;
    if !status.is_success() {
        bail!("API error ({}): {}", status, json);
    }

    json["choices"][0]["message"]["content"]
        .as_str()
        .map(|s| s.trim().to_string())
        .context("Unexpected OpenAI-compatible response shape")
}

async fn call_gemini(model: &str, system: &str, user: &str) -> Result<String> {
    let api_key = std::env::var("GEMINI_API_KEY")
        .or_else(|_| std::env::var("GOOGLE_API_KEY"))
        .context("GEMINI_API_KEY (or GOOGLE_API_KEY) not set")?;

    let url = format!(
        "https://generativelanguage.googleapis.com/v1beta/models/{}:generateContent",
        model
    );

    let body = json!({
        "systemInstruction": {
            "parts": [{"text": system}]
        },
        "contents": [{
            "role": "user",
            "parts": [{"text": user}]
        }],
        "generationConfig": {
            "maxOutputTokens": 600
        }
    });

    let client = reqwest::Client::new();
    let resp = client
        .post(&url)
        .header("x-goog-api-key", api_key)
        .header("content-type", "application/json")
        .json(&body)
        .send()
        .await
        .context("Gemini API request failed")?;

    let status = resp.status();
    let json: Value = resp.json().await?;
    if !status.is_success() {
        bail!("Gemini API error ({}): {}", status, json);
    }

    json["candidates"][0]["content"]["parts"][0]["text"]
        .as_str()
        .map(|s| s.trim().to_string())
        .context("Unexpected Gemini response shape")
}

async fn call_ollama(model: &str, system: &str, user: &str) -> Result<String> {
    let host = std::env::var("OLLAMA_HOST").unwrap_or_else(|_| "http://localhost:11434".to_string());
    let url = format!("{}/api/chat", host.trim_end_matches('/'));

    let body = json!({
        "model": model,
        "stream": false,
        "messages": [
            {"role": "system", "content": system},
            {"role": "user", "content": user}
        ]
    });

    let client = reqwest::Client::new();
    let resp = client
        .post(&url)
        .header("content-type", "application/json")
        .json(&body)
        .send()
        .await
        .with_context(|| format!("Ollama request to {} failed (is the daemon running?)", url))?;

    let status = resp.status();
    let json: Value = resp.json().await?;
    if !status.is_success() {
        bail!("Ollama error ({}): {}", status, json);
    }

    json["message"]["content"]
        .as_str()
        .map(|s| s.trim().to_string())
        .context("Unexpected Ollama response shape")
}

fn build_user_prompt(file: &FileInfo, git: &GitInfo) -> String {
    let mut s = String::new();
    s.push_str("Write a eulogy for the following source code file that has died.\n\n");
    s.push_str("METADATA (do not quote any actual source code, only use this metadata):\n");
    s.push_str(&format!("- File: {}\n", file.filename));
    s.push_str(&format!("- Language: {}\n", file.language));
    s.push_str(&format!("- Lines of code: {}\n", file.line_count));
    if let Some(birth) = git.birth_date {
        s.push_str(&format!("- Born: {}\n", birth.format("%B %Y")));
    }
    if let Some(age) = git.age_days {
        s.push_str(&format!("- Age at death: {} days\n", age));
    }
    s.push_str(&format!("- Total commits: {}\n", git.commit_count));
    s.push_str(&format!(
        "- Contributors ({}): {}\n",
        git.contributors.len(),
        git.contributors.join(", ")
    ));
    if let Some(author) = &git.original_author {
        s.push_str(&format!("- Original author: {}\n", author));
    }
    if git.renamed_count > 0 {
        s.push_str(&format!(
            "- Renamed {} time(s) during its life\n",
            git.renamed_count
        ));
    }
    if !file.todos.is_empty() {
        s.push_str(&format!(
            "- Unresolved TODOs at time of death ({}):\n",
            file.todos.len()
        ));
        for t in &file.todos {
            s.push_str(&format!("  - {}\n", t));
        }
    }

    s.push_str("\nGuidance:\n");
    s.push_str("- Write 2 to 3 short paragraphs.\n");
    s.push_str("- Be specific to this file's life - reference real metadata.\n");
    s.push_str("- Do not include the original code, only allude to its character.\n");
    s.push_str("- End with a single resonant closing line on its own paragraph.\n");
    s.push_str("- Stay in the assigned tone.\n");
    s
}
