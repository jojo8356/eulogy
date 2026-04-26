use anyhow::Result;
use std::path::Path;
use std::process::Command;

#[derive(Debug, Clone)]
pub struct FileInfo {
    pub path: String,
    pub filename: String,
    pub language: String,
    pub line_count: usize,
    pub byte_size: usize,
    pub todos: Vec<String>,
    pub still_exists: bool,
}

pub fn analyze(path: &str) -> Result<FileInfo> {
    let p = Path::new(path);
    let filename = p
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| path.to_string());
    let language = detect_lang(path);

    let still_exists = p.exists();
    let content = if still_exists {
        std::fs::read_to_string(path).unwrap_or_default()
    } else {
        try_recover_deleted(path).unwrap_or_default()
    };

    let line_count = content.lines().count();
    let byte_size = content.len();
    let todos: Vec<String> = content
        .lines()
        .filter(|l| {
            l.contains("TODO") || l.contains("FIXME") || l.contains("XXX") || l.contains("HACK")
        })
        .take(5)
        .map(|s| s.trim().to_string())
        .collect();

    Ok(FileInfo {
        path: path.to_string(),
        filename,
        language,
        line_count,
        byte_size,
        todos,
        still_exists,
    })
}

fn try_recover_deleted(path: &str) -> Option<String> {
    let log = Command::new("git")
        .args([
            "log",
            "--all",
            "--diff-filter=D",
            "-1",
            "--format=%H",
            "--",
            path,
        ])
        .output()
        .ok()?;
    let commit = String::from_utf8_lossy(&log.stdout).trim().to_string();
    if commit.is_empty() {
        return None;
    }
    let show = Command::new("git")
        .args(["show", &format!("{}^:{}", commit, path)])
        .output()
        .ok()?;
    if !show.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&show.stdout).to_string())
}

fn detect_lang(path: &str) -> String {
    let ext = Path::new(path)
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("");
    match ext {
        "rs" => "Rust",
        "rb" => "Ruby",
        "py" => "Python",
        "js" | "mjs" | "cjs" => "JavaScript",
        "ts" => "TypeScript",
        "tsx" => "TypeScript React",
        "jsx" => "JavaScript React",
        "go" => "Go",
        "java" => "Java",
        "kt" | "kts" => "Kotlin",
        "swift" => "Swift",
        "c" | "h" => "C",
        "cpp" | "cc" | "cxx" | "hpp" => "C++",
        "cs" => "C#",
        "php" => "PHP",
        "scala" => "Scala",
        "elm" => "Elm",
        "ex" | "exs" => "Elixir",
        "erl" => "Erlang",
        "clj" => "Clojure",
        "hs" => "Haskell",
        "ml" => "OCaml",
        "lua" => "Lua",
        "sh" | "bash" => "Shell",
        "html" => "HTML",
        "css" => "CSS",
        "scss" | "sass" => "Sass",
        "vue" => "Vue",
        "svelte" => "Svelte",
        "sql" => "SQL",
        "yml" | "yaml" => "YAML",
        "toml" => "TOML",
        "json" => "JSON",
        "xml" => "XML",
        "md" => "Markdown",
        _ => "code",
    }
    .to_string()
}
