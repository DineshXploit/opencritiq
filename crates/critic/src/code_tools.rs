use regex::Regex;
use serde::{Deserialize, Serialize};
use shared_types::{OcResult, OpenCritiqError};
use std::path::{Path, PathBuf};
use tokio::process::Command;

const ALLOWED_COMMANDS: &[&str] = &["cargo", "npm", "npx", "tsc", "git", "curl", "vercel"];
const SKIP_DIRS: &[&str] = &[".git", "node_modules", "target", "dist", ".next"];

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CodeMatch {
    pub file: String,
    pub line: usize,
    pub snippet: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EditResult {
    pub file: String,
    pub dry_run: bool,
    pub applied: bool,
    pub diff_preview: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CommandOutput {
    pub program: String,
    pub args: Vec<String>,
    pub exit_code: i32,
    pub stdout: String,
    pub stderr: String,
}

/// Ensures path stays strictly inside repo_root (prevents path traversal).
pub fn resolve_safe_path(repo_root: &Path, rel: &str) -> OcResult<PathBuf> {
    let root = repo_root
        .canonicalize()
        .map_err(|e| OpenCritiqError::Validation(format!("Invalid repo root: {}", e)))?;
    let joined = root.join(rel);
    // Reject explicit parent-traversal segments before canonicalization.
    for comp in Path::new(rel).components() {
        if matches!(comp, std::path::Component::ParentDir) {
            return Err(OpenCritiqError::PermissionDenied(format!(
                "Path traversal ('..') is forbidden: {}",
                rel
            )));
        }
    }
    let candidate = if joined.exists() {
        joined
            .canonicalize()
            .map_err(|e| OpenCritiqError::Validation(e.to_string()))?
    } else {
        let mut cur = joined.as_path();
        let mut suffix = Vec::new();
        while !cur.exists() {
            if let Some(name) = cur.file_name() {
                suffix.push(name.to_os_string());
            }
            cur = cur
                .parent()
                .ok_or_else(|| OpenCritiqError::Validation("Invalid target path".into()))?;
        }
        let mut base = cur
            .canonicalize()
            .map_err(|e| OpenCritiqError::Validation(e.to_string()))?;
        for seg in suffix.into_iter().rev() {
            base.push(seg);
        }
        base
    };
    if !candidate.starts_with(&root) {
        return Err(OpenCritiqError::PermissionDenied(format!(
            "Path escapes repository root: {}",
            rel
        )));
    }
    Ok(candidate)
}

pub fn read_file(repo_root: &Path, rel_path: &str, max_bytes: usize) -> OcResult<String> {
    let path = resolve_safe_path(repo_root, rel_path)?;
    let content = std::fs::read_to_string(&path)
        .map_err(|e| OpenCritiqError::Adapter(format!("Failed to read '{}': {}", rel_path, e)))?;
    if content.len() > max_bytes {
        Ok(content.chars().take(max_bytes).collect())
    } else {
        Ok(content)
    }
}

pub fn search_code(
    repo_root: &Path,
    pattern: &str,
    max_results: usize,
) -> OcResult<Vec<CodeMatch>> {
    let re = Regex::new(pattern)
        .map_err(|e| OpenCritiqError::Validation(format!("Invalid regex '{}': {}", pattern, e)))?;
    let root = repo_root
        .canonicalize()
        .map_err(|e| OpenCritiqError::Validation(e.to_string()))?;
    let mut matches = Vec::new();
    walk_search(&root, &root, &re, max_results.clamp(1, 200), &mut matches);
    Ok(matches)
}

fn walk_search(root: &Path, dir: &Path, re: &Regex, limit: usize, out: &mut Vec<CodeMatch>) {
    if out.len() >= limit {
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        if out.len() >= limit {
            break;
        }
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if path.is_dir() {
            if !SKIP_DIRS.contains(&name.as_str()) {
                walk_search(root, &path, re, limit, out);
            }
            continue;
        }
        if let Ok(content) = std::fs::read_to_string(&path) {
            let rel = path
                .strip_prefix(root)
                .unwrap_or(&path)
                .display()
                .to_string();
            for (idx, line) in content.lines().enumerate() {
                if re.is_match(line) {
                    out.push(CodeMatch {
                        file: rel.clone(),
                        line: idx + 1,
                        snippet: line.trim().chars().take(160).collect(),
                    });
                    if out.len() >= limit {
                        break;
                    }
                }
            }
        }
    }
}

/// Replaces exact substring with diff preview. Defaults to dry_run=true for safety.
pub fn edit_file(
    repo_root: &Path,
    rel_path: &str,
    old_text: &str,
    new_text: &str,
    dry_run: bool,
) -> OcResult<EditResult> {
    let path = resolve_safe_path(repo_root, rel_path)?;
    let original = std::fs::read_to_string(&path)
        .map_err(|e| OpenCritiqError::Adapter(format!("Failed to read '{}': {}", rel_path, e)))?;
    if !original.contains(old_text) {
        return Err(OpenCritiqError::Validation(format!(
            "Target snippet not found in '{}'",
            rel_path
        )));
    }
    let updated = original.replacen(old_text, new_text, 1);
    let diff_preview = format!(
        "--- {}\n+++ {}\n- {}\n+ {}",
        rel_path, rel_path, old_text, new_text
    );
    if !dry_run {
        std::fs::write(&path, &updated).map_err(|e| {
            OpenCritiqError::Adapter(format!("Failed to write '{}': {}", rel_path, e))
        })?;
    }
    Ok(EditResult {
        file: rel_path.into(),
        dry_run,
        applied: !dry_run,
        diff_preview,
    })
}

pub fn write_file(
    repo_root: &Path,
    rel_path: &str,
    content: &str,
    dry_run: bool,
) -> OcResult<EditResult> {
    let path = resolve_safe_path(repo_root, rel_path)?;
    let preview = format!("+++ {} ({} bytes)", rel_path, content.len());
    if !dry_run {
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        std::fs::write(&path, content).map_err(|e| {
            OpenCritiqError::Adapter(format!("Failed to write '{}': {}", rel_path, e))
        })?;
    }
    Ok(EditResult {
        file: rel_path.into(),
        dry_run,
        applied: !dry_run,
        diff_preview: preview,
    })
}

/// Runs strictly allowlisted commands using arg arrays (no shell interpolation).
pub async fn run_allowlisted_command(
    repo_root: &Path,
    program: &str,
    args: &[String],
) -> OcResult<CommandOutput> {
    if !ALLOWED_COMMANDS.contains(&program) {
        return Err(OpenCritiqError::PermissionDenied(format!(
            "Command '{}' is not in allowlist ({:?})",
            program, ALLOWED_COMMANDS
        )));
    }
    let mut cmd = if cfg!(windows) && matches!(program, "npm" | "npx" | "tsc" | "vercel") {
        let mut c = Command::new("cmd");
        c.arg("/C").arg(program).args(args);
        c
    } else {
        let mut c = Command::new(program);
        c.args(args);
        c
    };
    let out = cmd
        .current_dir(repo_root)
        .output()
        .await
        .map_err(|e| {
            if program == "git" && e.kind() == std::io::ErrorKind::NotFound {
                OpenCritiqError::DependencyMissing(
                    "git is not installed or not on PATH — install Git (or portable Git) and add it to PATH.".into(),
                )
            } else {
                OpenCritiqError::Adapter(format!("Failed to run '{}': {}", program, e))
            }
        })?;
    Ok(CommandOutput {
        program: program.into(),
        args: args.to_vec(),
        exit_code: out.status.code().unwrap_or(-1),
        stdout: String::from_utf8_lossy(&out.stdout)
            .chars()
            .take(16_000)
            .collect(),
        stderr: String::from_utf8_lossy(&out.stderr)
            .chars()
            .take(16_000)
            .collect(),
    })
}

/// Maps a DOM `data-component` name (e.g. "MovieCard") to a likely source file in repo_root.
pub fn resolve_component_file(repo_root: &Path, component_name: &str) -> Option<String> {
    let needle = format!(
        "(function|const|class)\\s+{}\\b",
        regex::escape(component_name)
    );
    search_code(repo_root, &needle, 3)
        .ok()
        .and_then(|mut m| m.drain(..).next().map(|c| c.file))
}
