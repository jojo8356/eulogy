use anyhow::{Context, Result};
use colored::Colorize;
use std::fs::OpenOptions;
use std::io::Write;
use std::process::Command;

use crate::analysis::FileInfo;
use crate::cli::Format;
use crate::git::GitInfo;

pub fn render(format: &Format, eulogy: &str, file: &FileInfo, git: &GitInfo) -> Result<()> {
    match format {
        Format::Terminal => render_terminal(eulogy, file, git),
        Format::Linkedin => render_linkedin(eulogy, file, git),
        Format::Markdown => render_markdown(eulogy, file, git),
    }
}

fn center(text: &str, width: usize) -> String {
    let len = text.chars().count();
    if len >= width {
        return text.to_string();
    }
    let pad = width - len;
    let left = pad / 2;
    let right = pad - left;
    format!("{}{}{}", " ".repeat(left), text, " ".repeat(right))
}

fn render_terminal(eulogy: &str, file: &FileInfo, git: &GitInfo) -> Result<()> {
    let inner_width = 46;
    let birth = git
        .birth_date
        .map(|d| d.format("%B %d, %Y").to_string())
        .unwrap_or_else(|| "Unknown".to_string());
    let death = git.death_date.format("%B %d, %Y").to_string();
    let dates = format!("{} — {}", birth, death);

    println!();
    println!("  {}", "╔════════════════════════════════════════════════╗".dimmed());
    println!("  {}", format!("║{}║", center("IN LOVING MEMORY", inner_width + 2)).bold().white());
    println!("  {}", "║                                                ║".dimmed());
    println!("  {}", format!("║{}║", center(&file.filename, inner_width + 2)).bold().cyan());
    println!("  {}", format!("║{}║", center(&dates, inner_width + 2)).dimmed());
    println!("  {}", "╚════════════════════════════════════════════════╝".dimmed());
    println!();

    for line in eulogy.lines() {
        println!("  {}", line);
    }

    println!();
    println!(
        "  {} {} lines · {} commits · {} contributor{}",
        "Survived by:".dimmed(),
        file.line_count,
        git.commit_count,
        git.contributors.len(),
        if git.contributors.len() == 1 { "" } else { "s" }
    );
    println!();

    Ok(())
}

fn render_linkedin(eulogy: &str, file: &FileInfo, git: &GitInfo) -> Result<()> {
    let birth = git
        .birth_date
        .map(|d| d.format("%B %Y").to_string())
        .unwrap_or_else(|| "the early days".to_string());
    let death = git.death_date.format("%B %Y").to_string();

    println!("💀 In Memoriam: {}", file.filename);
    println!();
    println!("Born: {} · Died: {}", birth, death);
    println!(
        "{} lines · {} commits · {} contributor{}",
        file.line_count,
        git.commit_count,
        git.contributors.len(),
        if git.contributors.len() == 1 { "" } else { "s" }
    );
    println!();
    println!("{}", eulogy);
    println!();
    println!("Generated with eulogy 🕯️");
    println!();
    println!("#refactoring #cleancode #softwareengineering #goodbye");
    Ok(())
}

fn render_markdown(eulogy: &str, file: &FileInfo, git: &GitInfo) -> Result<()> {
    print!("{}", build_markdown(eulogy, file, git));
    Ok(())
}

fn build_markdown(eulogy: &str, file: &FileInfo, git: &GitInfo) -> String {
    let birth = git
        .birth_date
        .map(|d| d.format("%B %d, %Y").to_string())
        .unwrap_or_else(|| "Unknown".to_string());
    let death = git.death_date.format("%B %d, %Y").to_string();

    let mut s = String::new();
    s.push_str(&format!("## {}\n\n", file.filename));
    s.push_str(&format!("*{} — {}*\n\n", birth, death));
    s.push_str(eulogy);
    s.push_str("\n\n");
    s.push_str(&format!("- **Language:** {}\n", file.language));
    s.push_str(&format!("- **Lines:** {}\n", file.line_count));
    s.push_str(&format!("- **Commits:** {}\n", git.commit_count));
    if !git.contributors.is_empty() {
        s.push_str(&format!(
            "- **Contributors:** {}\n",
            git.contributors.join(", ")
        ));
    }
    s.push_str("\n---\n\n");
    s
}

pub fn append_memorial(eulogy: &str, file: &FileInfo, git: &GitInfo) -> Result<()> {
    let repo_root_out = Command::new("git")
        .args(["rev-parse", "--show-toplevel"])
        .output()
        .context("not in a git repository")?;
    if !repo_root_out.status.success() {
        anyhow::bail!("not in a git repository, cannot create MEMORIAL.md");
    }
    let root = String::from_utf8_lossy(&repo_root_out.stdout).trim().to_string();
    let path = format!("{}/MEMORIAL.md", root);

    let exists = std::path::Path::new(&path).exists();
    let mut f = OpenOptions::new().create(true).append(true).open(&path)?;

    if !exists {
        writeln!(
            f,
            "# Memorial\n\n*A record of the code we have laid to rest.*\n\n---\n"
        )?;
    }

    f.write_all(build_markdown(eulogy, file, git).as_bytes())?;

    eprintln!("📜 Appended to {}", path);
    Ok(())
}
