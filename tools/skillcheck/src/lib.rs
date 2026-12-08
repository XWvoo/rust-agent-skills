//! Validate Agent Skills: folders that contain a `SKILL.md` file with YAML
//! frontmatter (`name`, `description`) followed by Markdown instructions.
//!
//! The format is used by Claude Code, OpenAI Codex and other coding agents.
//! `skillcheck` catches the mistakes that make a skill silently fail to load
//! or fail to trigger: a missing or mismatched `name`, an over-long
//! `description`, unclosed code fences, and links to files that don't exist.

use std::fmt;
use std::path::{Path, PathBuf};

use serde::Serialize;

/// Maximum length of a skill `name`.
pub const MAX_NAME_LEN: usize = 64;
/// Maximum length of a skill `description`.
pub const MAX_DESCRIPTION_LEN: usize = 1024;
/// SKILL.md bodies longer than this should move detail into reference files.
pub const MAX_BODY_LINES: usize = 500;

/// How serious an [`Issue`] is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    /// The skill is broken or will not load correctly.
    Error,
    /// The skill loads, but is likely to trigger poorly or be hard to use.
    Warning,
}

impl fmt::Display for Severity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Error => f.write_str("error"),
            Self::Warning => f.write_str("warning"),
        }
    }
}

/// A single problem found in a skill.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Issue {
    /// How serious the problem is.
    pub severity: Severity,
    /// Human-readable explanation, including how to fix it.
    pub message: String,
}

impl Issue {
    fn error(message: impl Into<String>) -> Self {
        Self {
            severity: Severity::Error,
            message: message.into(),
        }
    }

    fn warning(message: impl Into<String>) -> Self {
        Self {
            severity: Severity::Warning,
            message: message.into(),
        }
    }
}

/// The parsed YAML frontmatter of a `SKILL.md` file.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Frontmatter {
    /// The `name:` field, if present.
    pub name: Option<String>,
    /// The `description:` field, if present.
    pub description: Option<String>,
}

/// A `SKILL.md` split into frontmatter and body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkillDoc {
    /// Parsed frontmatter fields.
    pub frontmatter: Frontmatter,
    /// Everything after the closing `---`.
    pub body: String,
}

/// Why a `SKILL.md` could not be split into frontmatter and body.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParseError {
    /// The file does not start with a `---` line.
    MissingFrontmatter,
    /// The opening `---` is never closed.
    UnclosedFrontmatter,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingFrontmatter => {
                f.write_str("SKILL.md must start with a `---` frontmatter block")
            }
            Self::UnclosedFrontmatter => {
                f.write_str("frontmatter block is never closed with `---`")
            }
        }
    }
}

impl std::error::Error for ParseError {}

/// Split a `SKILL.md` into its frontmatter fields and body.
///
/// Supports plain, quoted, and folded (`>` / `|`) scalar values, which covers
/// how skill frontmatter is written in practice.
///
/// # Errors
///
/// Returns a [`ParseError`] if the frontmatter block is missing or unclosed.
///
/// # Examples
///
/// ```
/// let doc = skillcheck::parse_skill_md(
///     "---\nname: demo\ndescription: Use when testing.\n---\n# Demo\n",
/// ).unwrap();
/// assert_eq!(doc.frontmatter.name.as_deref(), Some("demo"));
/// assert_eq!(doc.body, "# Demo\n");
/// ```
pub fn parse_skill_md(text: &str) -> Result<SkillDoc, ParseError> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut lines = text.split_inclusive('\n');

    match lines.next() {
        Some(first) if first.trim_end() == "---" => {}
        _ => return Err(ParseError::MissingFrontmatter),
    }

    let mut yaml_lines = Vec::new();
    let mut closed = false;
    let mut consumed = text.split_inclusive('\n').next().map_or(0, str::len);
    for line in lines.by_ref() {
        consumed += line.len();
        if line.trim_end() == "---" {
            closed = true;
            break;
        }
        yaml_lines.push(line.trim_end_matches(['\n', '\r']));
    }
    if !closed {
        return Err(ParseError::UnclosedFrontmatter);
    }

    Ok(SkillDoc {
        frontmatter: parse_fields(&yaml_lines),
        body: text[consumed..].to_owned(),
    })
}

fn parse_fields(lines: &[&str]) -> Frontmatter {
    let mut fm = Frontmatter::default();
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];
        i += 1;
        // Only top-level keys matter; nested keys are indented.
        if line.starts_with([' ', '\t']) || line.trim_start().starts_with('#') {
            continue;
        }
        let Some((key, raw)) = line.split_once(':') else {
            continue;
        };
        let raw = raw.trim();

        let value = if matches!(raw, ">" | "|" | ">-" | "|-") {
            let mut parts = Vec::new();
            while i < lines.len() && (lines[i].starts_with([' ', '\t']) || lines[i].is_empty()) {
                parts.push(lines[i].trim());
                i += 1;
            }
            let sep = if raw.starts_with('>') { " " } else { "\n" };
            parts.join(sep).trim().to_owned()
        } else {
            unquote(raw).to_owned()
        };

        match key.trim() {
            "name" => fm.name = Some(value),
            "description" => fm.description = Some(value),
            _ => {}
        }
    }
    fm
}

fn unquote(s: &str) -> &str {
    for q in ['"', '\''] {
        if s.len() >= 2 && s.starts_with(q) && s.ends_with(q) {
            return &s[1..s.len() - 1];
        }
    }
    s
}

/// Whether `name` is lowercase kebab-case: `a-z`, `0-9`, single hyphens.
///
/// ```
/// assert!(skillcheck::is_kebab_case("rust-error-handling"));
/// assert!(!skillcheck::is_kebab_case("Rust_Errors"));
/// assert!(!skillcheck::is_kebab_case("double--hyphen"));
/// ```
#[must_use]
pub fn is_kebab_case(name: &str) -> bool {
    !name.is_empty()
        && !name.starts_with('-')
        && !name.ends_with('-')
        && !name.contains("--")
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// Check a parsed skill against the format rules.
///
/// `dir_name` is the name of the folder containing `SKILL.md`; the
/// frontmatter `name` must match it. `skill_dir`, when given, is used to
/// verify that relative links in the body point at files that exist.
#[must_use]
pub fn check_doc(doc: &SkillDoc, dir_name: &str, skill_dir: Option<&Path>) -> Vec<Issue> {
    let mut issues = Vec::new();
    check_name(doc.frontmatter.name.as_deref(), dir_name, &mut issues);
    check_description(doc.frontmatter.description.as_deref(), &mut issues);
    check_body(&doc.body, skill_dir, &mut issues);
    issues
}

fn check_name(name: Option<&str>, dir_name: &str, issues: &mut Vec<Issue>) {
    match name {
        None | Some("") => issues.push(Issue::error("missing `name` in frontmatter")),
        Some(name) => {
            if !is_kebab_case(name) {
                issues.push(Issue::error(format!(
                    "`name` must be lowercase kebab-case (a-z, 0-9, -), got `{name}`"
                )));
            }
            if name.chars().count() > MAX_NAME_LEN {
                issues.push(Issue::error(format!(
                    "`name` is longer than {MAX_NAME_LEN} characters"
                )));
            }
            if name != dir_name {
                issues.push(Issue::error(format!(
                    "`name` is `{name}` but the folder is `{dir_name}`; they must match"
                )));
            }
        }
    }
}

fn check_description(description: Option<&str>, issues: &mut Vec<Issue>) {
    let Some(desc) = description.filter(|d| !d.trim().is_empty()) else {
        issues.push(Issue::error("missing `description` in frontmatter"));
        return;
    };
    let len = desc.chars().count();
    if len > MAX_DESCRIPTION_LEN {
        issues.push(Issue::error(format!(
            "`description` is {len} characters; the limit is {MAX_DESCRIPTION_LEN}"
        )));
    }
    if desc.contains(['<', '>']) {
        issues.push(Issue::error("`description` must not contain `<` or `>`"));
    }
    if len < 40 {
        issues.push(Issue::warning(
            "`description` is very short; agents choose skills by their description, so say what it does and when to use it",
        ));
    }
    let lower = desc.to_lowercase();
    if !(lower.contains("use when") || lower.contains("use this") || lower.contains("use for")) {
        issues.push(Issue::warning(
            "`description` should say when to use the skill (e.g. \"Use when ...\") so agents trigger it",
        ));
    }
}

fn check_body(body: &str, skill_dir: Option<&Path>, issues: &mut Vec<Issue>) {
    if body.trim().is_empty() {
        issues.push(Issue::error(
            "SKILL.md has no instructions after the frontmatter",
        ));
        return;
    }

    let line_count = body.lines().count();
    if line_count > MAX_BODY_LINES {
        issues.push(Issue::warning(format!(
            "body is {line_count} lines; keep SKILL.md under {MAX_BODY_LINES} and move detail into reference files"
        )));
    }

    let fences = body
        .lines()
        .filter(|l| l.trim_start().starts_with("```"))
        .count();
    if fences % 2 != 0 {
        issues.push(Issue::error("unclosed ``` code fence"));
    }

    if let Some(dir) = skill_dir {
        for target in relative_links(body) {
            if !dir.join(&target).exists() {
                issues.push(Issue::error(format!(
                    "link to `{target}` but that file does not exist"
                )));
            }
        }
    }
}

/// Relative Markdown link targets (`[text](path)`) outside code fences.
fn relative_links(body: &str) -> Vec<String> {
    let mut links = Vec::new();
    let mut in_fence = false;
    for line in body.lines() {
        if line.trim_start().starts_with("```") {
            in_fence = !in_fence;
            continue;
        }
        if in_fence {
            continue;
        }
        let mut rest = line;
        while let Some(start) = rest.find("](") {
            let after = &rest[start + 2..];
            let Some(end) = after.find(')') else { break };
            let target = after[..end].split('#').next().unwrap_or_default().trim();
            let is_external = target.contains("://") || target.starts_with("mailto:");
            if !target.is_empty() && !is_external && !target.starts_with('#') {
                links.push(target.to_owned());
            }
            rest = &after[end..];
        }
    }
    links
}

/// The result of checking one skill folder.
#[derive(Debug, Clone, Serialize)]
pub struct Report {
    /// Path to the skill folder.
    pub path: PathBuf,
    /// The skill's `name`, if one could be read.
    pub name: Option<String>,
    /// Every problem found, errors first.
    pub issues: Vec<Issue>,
}

impl Report {
    /// Number of issues with the given severity.
    #[must_use]
    pub fn count(&self, severity: Severity) -> usize {
        self.issues
            .iter()
            .filter(|i| i.severity == severity)
            .count()
    }
}

/// Check one skill folder (a directory containing `SKILL.md`).
///
/// # Errors
///
/// Returns an error only if `SKILL.md` exists but cannot be read; format
/// problems are reported as [`Issue`]s in the [`Report`].
pub fn check_skill_dir(dir: &Path) -> std::io::Result<Report> {
    let dir_name = dir
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or_default()
        .to_owned();
    let skill_md = dir.join("SKILL.md");

    if !skill_md.is_file() {
        return Ok(Report {
            path: dir.to_path_buf(),
            name: None,
            issues: vec![Issue::error("folder has no SKILL.md")],
        });
    }

    let text = std::fs::read_to_string(&skill_md)?;
    let (name, mut issues) = match parse_skill_md(&text) {
        Ok(doc) => (
            doc.frontmatter.name.clone(),
            check_doc(&doc, &dir_name, Some(dir)),
        ),
        Err(err) => (None, vec![Issue::error(err.to_string())]),
    };
    issues.sort_by_key(|i| i.severity != Severity::Error);
    Ok(Report {
        path: dir.to_path_buf(),
        name,
        issues,
    })
}

/// Find skill folders under `root`.
///
/// If `root` itself contains a `SKILL.md`, it is the only skill. Otherwise
/// every immediate subdirectory is treated as a skill, sorted by name.
///
/// # Errors
///
/// Returns an error if `root` cannot be read.
pub fn discover(root: &Path) -> std::io::Result<Vec<PathBuf>> {
    if root.join("SKILL.md").is_file() {
        return Ok(vec![root.to_path_buf()]);
    }
    let mut dirs = Vec::new();
    for entry in std::fs::read_dir(root)? {
        let entry = entry?;
        let hidden = entry.file_name().to_string_lossy().starts_with('.');
        if entry.file_type()?.is_dir() && !hidden {
            dirs.push(entry.path());
        }
    }
    dirs.sort();
    Ok(dirs)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn doc(frontmatter: &str, body: &str) -> SkillDoc {
        parse_skill_md(&format!("---\n{frontmatter}\n---\n{body}")).expect("valid test doc")
    }

    const GOOD_DESC: &str = "description: Write tests in Rust. Use when adding or fixing tests.";

    #[test]
    fn valid_skill_has_no_issues() {
        let d = doc(
            &format!("name: rust-testing\n{GOOD_DESC}"),
            "# Testing\nDo it.\n",
        );
        assert!(check_doc(&d, "rust-testing", None).is_empty());
    }

    #[test]
    fn rejects_file_without_frontmatter() {
        assert_eq!(
            parse_skill_md("# Hello\n"),
            Err(ParseError::MissingFrontmatter)
        );
    }

    #[test]
    fn rejects_unclosed_frontmatter() {
        assert_eq!(
            parse_skill_md("---\nname: x\n"),
            Err(ParseError::UnclosedFrontmatter)
        );
    }

    #[test]
    fn handles_crlf_line_endings() {
        let d = parse_skill_md("---\r\nname: demo\r\n---\r\nbody\r\n").expect("parses");
        assert_eq!(d.frontmatter.name.as_deref(), Some("demo"));
    }

    #[test]
    fn reads_quoted_and_folded_values() {
        let d = doc(
            "name: \"demo\"\ndescription: >\n  Line one\n  line two.",
            "x",
        );
        assert_eq!(d.frontmatter.name.as_deref(), Some("demo"));
        assert_eq!(
            d.frontmatter.description.as_deref(),
            Some("Line one line two.")
        );
    }

    #[test]
    fn name_must_match_folder() {
        let d = doc(&format!("name: other\n{GOOD_DESC}"), "body");
        let issues = check_doc(&d, "rust-testing", None);
        assert!(issues.iter().any(|i| i.message.contains("must match")));
    }

    #[test]
    fn name_must_be_kebab_case() {
        let d = doc(&format!("name: Rust_Testing\n{GOOD_DESC}"), "body");
        let issues = check_doc(&d, "Rust_Testing", None);
        assert!(
            issues
                .iter()
                .any(|i| i.severity == Severity::Error && i.message.contains("kebab"))
        );
    }

    #[test]
    fn long_description_is_an_error() {
        let long = "Use when x. ".repeat(100);
        let d = doc(&format!("name: a\ndescription: {long}"), "body");
        let issues = check_doc(&d, "a", None);
        assert!(issues.iter().any(|i| i.message.contains("limit")));
    }

    #[test]
    fn description_without_trigger_is_a_warning() {
        let d = doc(
            "name: a\ndescription: Lots of helpful guidance about writing Rust code.",
            "body",
        );
        let issues = check_doc(&d, "a", None);
        assert_eq!(issues.len(), 1);
        assert_eq!(issues[0].severity, Severity::Warning);
    }

    #[test]
    fn detects_unclosed_code_fence() {
        let d = doc(&format!("name: a\n{GOOD_DESC}"), "```rust\nfn main() {}\n");
        assert!(
            check_doc(&d, "a", None)
                .iter()
                .any(|i| i.message.contains("fence"))
        );
    }

    #[test]
    fn finds_relative_links_but_not_urls_or_code() {
        let body = "See [ref](references/x.md) and [web](https://a.b).\n```\n[no](skip.md)\n```\n";
        assert_eq!(relative_links(body), vec!["references/x.md".to_owned()]);
    }

    #[test]
    fn broken_link_is_reported() -> std::io::Result<()> {
        let tmp = tempfile::tempdir()?;
        let dir = tmp.path().join("demo");
        std::fs::create_dir(&dir)?;
        std::fs::write(
            dir.join("SKILL.md"),
            format!("---\nname: demo\n{GOOD_DESC}\n---\nRead [this](missing.md).\n"),
        )?;
        let report = check_skill_dir(&dir)?;
        assert_eq!(report.count(Severity::Error), 1);
        Ok(())
    }

    #[test]
    fn folder_without_skill_md_is_an_error() -> std::io::Result<()> {
        let tmp = tempfile::tempdir()?;
        let report = check_skill_dir(tmp.path())?;
        assert_eq!(report.count(Severity::Error), 1);
        Ok(())
    }
}
