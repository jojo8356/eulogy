use clap::{Parser, ValueEnum};

#[derive(Parser, Debug)]
#[command(name = "eulogy")]
#[command(about = "Every line of code deserves a goodbye.")]
#[command(version)]
pub struct Args {
    /// Path to the file (works on existing files or files deleted in git history)
    pub path: String,

    /// The tone of the eulogy
    #[arg(short, long, value_enum, default_value_t = Tone::Default)]
    pub tone: Tone,

    /// Output format
    #[arg(short, long, value_enum, default_value_t = Format::Terminal)]
    pub format: Format,

    /// Append the eulogy to MEMORIAL.md at the repo root
    #[arg(long)]
    pub commit: bool,

    /// Skip the LLM and use offline templates only
    #[arg(long)]
    pub no_llm: bool,

    /// LLM provider (auto picks the first one with credentials)
    #[arg(short, long, value_enum, default_value_t = Provider::Auto)]
    pub provider: Provider,

    /// Override the model name (defaults depend on provider)
    #[arg(short, long)]
    pub model: Option<String>,
}

#[derive(Copy, Clone, Debug, ValueEnum, PartialEq, Eq)]
pub enum Tone {
    Default,
    Shakespeare,
    Corporate,
    GenZ,
    FrenchPhilosopher,
    Gangster,
}

#[derive(Copy, Clone, Debug, ValueEnum, PartialEq, Eq)]
pub enum Format {
    Terminal,
    Linkedin,
    Markdown,
}

#[derive(Copy, Clone, Debug, ValueEnum, PartialEq, Eq)]
pub enum Provider {
    Auto,
    Anthropic,
    Openai,
    Gemini,
    Mistral,
    Ollama,
}
