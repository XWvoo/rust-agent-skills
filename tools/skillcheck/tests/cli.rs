//! End-to-end tests: run the real `skillcheck` binary.

use std::path::{Path, PathBuf};

use assert_cmd::Command;
use predicates::str::contains;

fn skillcheck() -> Command {
    let mut cmd = Command::cargo_bin("skillcheck").expect("binary builds");
    cmd.env("NO_COLOR", "1");
    cmd
}

/// The real skills shipped in this repository.
fn repo_skills() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../skills")
}

fn write_skill(root: &Path, folder: &str, frontmatter: &str, body: &str) {
    let dir = root.join(folder);
    std::fs::create_dir_all(&dir).expect("mkdir");
    std::fs::write(
        dir.join("SKILL.md"),
        format!("---\n{frontmatter}\n---\n{body}"),
    )
    .expect("write");
}

#[test]
fn every_shipped_skill_passes_strict() {
    skillcheck()
        .arg(repo_skills())
        .arg("--strict")
        .assert()
        .success()
        .stdout(contains("0 errors, 0 warnings"));
}

#[test]
fn errors_fail_and_are_labelled_by_folder() {
    let tmp = tempfile::tempdir().expect("tempdir");
    write_skill(
        tmp.path(),
        "notes",
        "name: Notes\ndescription: Notes. Use when writing notes for the team.",
        "x",
    );
    skillcheck()
        .arg(tmp.path())
        .assert()
        .code(1)
        .stdout(contains("[FAIL] notes"))
        .stdout(contains("must match"));
}

#[test]
fn warnings_pass_unless_strict() {
    let tmp = tempfile::tempdir().expect("tempdir");
    write_skill(
        tmp.path(),
        "deploy",
        "name: deploy\ndescription: Deploys the app with zero downtime and health checks.",
        "Steps.",
    );
    skillcheck()
        .arg(tmp.path())
        .assert()
        .success()
        .stdout(contains("[WARN] deploy"));
    skillcheck()
        .arg(tmp.path())
        .arg("--strict")
        .assert()
        .code(1);
}

#[test]
fn json_output_parses() {
    let out = skillcheck()
        .arg(repo_skills())
        .arg("--json")
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let reports: serde_json::Value = serde_json::from_slice(&out).expect("valid json");
    assert_eq!(reports.as_array().map(Vec::len), Some(10));
}

#[test]
fn github_format_emits_annotations() {
    let tmp = tempfile::tempdir().expect("tempdir");
    write_skill(
        tmp.path(),
        "bad",
        "name: other\ndescription: Something. Use when testing annotations output.",
        "x",
    );
    skillcheck()
        .arg(tmp.path())
        .args(["--format", "github"])
        .assert()
        .code(1)
        .stdout(contains("::error file="))
        .stdout(contains("SKILL.md,title=skillcheck%3A bad::"));
}

#[test]
fn missing_path_is_a_usage_error() {
    skillcheck()
        .arg("/definitely/not/here")
        .assert()
        .code(2)
        .stderr(contains("error:"));
}
