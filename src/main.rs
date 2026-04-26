mod analysis;
mod cli;
mod git;
mod llm;
mod output;
mod tones;

use anyhow::Result;
use clap::Parser;

#[tokio::main]
async fn main() -> Result<()> {
    let args = cli::Args::parse();

    let git_info = git::extract(&args.path)?;
    let file_info = analysis::analyze(&args.path)?;

    let has_provider =
        args.provider != cli::Provider::Auto || llm::detect_provider().is_some();
    let use_llm = !args.no_llm && has_provider;

    let eulogy_text = if use_llm {
        match llm::generate(
            args.provider,
            args.model.as_deref(),
            &args.tone,
            &file_info,
            &git_info,
        )
        .await
        {
            Ok(text) => text,
            Err(e) => {
                eprintln!("⚠️  LLM call failed ({}). Falling back to offline template.", e);
                tones::offline_eulogy(&args.tone, &file_info, &git_info)
            }
        }
    } else {
        tones::offline_eulogy(&args.tone, &file_info, &git_info)
    };

    output::render(&args.format, &eulogy_text, &file_info, &git_info)?;

    if args.commit {
        output::append_memorial(&eulogy_text, &file_info, &git_info)?;
    }

    Ok(())
}
