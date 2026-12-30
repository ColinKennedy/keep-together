mod analysis;
mod config;
use clap::Parser;
use std::{collections::BTreeMap, fs, path::PathBuf, process::ExitCode};

#[derive(Parser)]
#[command(version, about)]
struct Cli {
    /// Python files or directories to inspect.
    #[arg(default_value = ".")]
    paths: Vec<PathBuf>,
    /// Emit a JSON array of diagnostics.
    #[arg(long)]
    json: bool,
    /// Fail with code 1 for any finding.
    #[arg(long)]
    strict: bool,
    #[command(flatten)]
    options: config::Options,
}

#[derive(serde::Serialize)]
struct Finding {
    path: String,
    line: usize,
    code: &'static str,
    severity: &'static str,
    message: String,
}

fn run(cli: Cli) -> Result<ExitCode, String> {
    let mut policy = config::Config::new(cli.options)?;
    let mut files = BTreeMap::new();
    for root in cli.paths {
        for entry in ignore::WalkBuilder::new(&root)
            .filter_entry(|e| {
                !matches!(
                    e.file_name().to_str(),
                    Some("__pycache__" | "venv" | "node_modules" | "target")
                )
            })
            .build()
        {
            let path = entry.map_err(|e| e.to_string())?.into_path();
            if path.extension().is_some_and(|ext| ext == "py") && path.is_file() {
                let absolute = path
                    .canonicalize()
                    .map_err(|e| format!("{}: {e}", path.display()))?;
                files.entry(absolute).or_insert(path);
            } else if path == root && path.is_file() {
                return Err(format!("expected a .py file: {}", path.display()));
            }
        }
    }
    let mut findings = Vec::new();
    for (absolute, path) in files {
        let ignored = policy.ignored(&absolute)?;
        if ignored.all() {
            continue;
        }
        let display = path.display().to_string();
        let source = fs::read_to_string(&path).map_err(|e| format!("{display}: {e}"))?;
        let parsed =
            ruff_python_parser::parse_module(&source).map_err(|e| format!("{display}: {e}"))?;
        let suppress =
            config::Suppressions::read(ignored, policy.no_inline_ignores, &source, parsed.tokens());
        // Deduplicate only after applying inline ignores. Prefer the earliest
        // unsuppressed caller, even when names sort in a different order.
        let mut boundaries = BTreeMap::new();
        analysis::review(
            &parsed.syntax().body,
            &source,
            |line, code, message, key| {
                if !suppress.at(line).contains(code) {
                    let entry = boundaries.entry((code, key)).or_insert_with(Vec::new);
                    entry.push(Finding {
                        path: display.clone(),
                        line,
                        code,
                        severity: if cli.strict { "error" } else { "warning" },
                        message,
                    });
                }
            },
        );
        for mut examples in boundaries.into_values() {
            examples.sort_by_key(|f| f.line);
            let mut first = examples.remove(0);
            if !examples.is_empty() {
                let lines = examples
                    .iter()
                    .map(|f| f.line.to_string())
                    .collect::<Vec<_>>()
                    .join(", ");
                let label = if examples.len() == 1 { "line" } else { "lines" };
                first.message.push_str(&format!(
                    " Same helper inputs also passed on {label} {lines}."
                ));
            }
            findings.push(first);
        }
    }

    findings.sort_by(|a, b| (&a.path, a.line).cmp(&(&b.path, b.line)));
    if cli.json {
        println!(
            "{}",
            serde_json::to_string(&findings).map_err(|e| e.to_string())?
        );
    } else {
        for f in &findings {
            println!("{}:{}: {} {}", f.path, f.line, f.severity, f.code);
            for sentence in f.message.split_inclusive(". ") {
                let mut line = String::new();
                for word in sentence.split_whitespace() {
                    if !line.is_empty() && line.len() + 1 + word.len() > 76 {
                        println!("    {line}");
                        line.clear();
                    }
                    if !line.is_empty() {
                        line.push(' ');
                    }
                    line.push_str(word);
                }
                println!("    {line}");
            }
        }
    }
    Ok(ExitCode::from(u8::from(cli.strict && !findings.is_empty())))
}

fn main() -> ExitCode {
    run(Cli::parse()).unwrap_or_else(|e| {
        eprintln!("keep-together: {e}");
        ExitCode::from(2)
    })
}
