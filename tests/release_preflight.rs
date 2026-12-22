use std::fs;
use std::path::Path;
use std::process::Command;

use panrelease::engine;
use panrelease::system::NativeSystem;

fn git(dir: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .args(args)
        .current_dir(dir)
        .output()
        .expect("failed to run git");
    assert!(
        output.status.success(),
        "git {args:?} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).trim().to_string()
}

const GOOD: &str = r#"
[modules.good]
path = "good"
packageManager = "Generic"
file = "version.json"
format = "json"
versionField = "version"
main = true

[modules.good.hooks.after_rel]
mark = ["touch", "hook-ran"]
"#;

const VERSION: &str = r#"{"version": "0.1.0"}"#;

/// Check that a failed release preserves the entire worktree, HEAD and tags.
fn assert_preflight_fails(config: &str, files: &[(&str, &str)], expected: &str) {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    let changelog = "# Changelog\n\n## [Unreleased]\n";
    let mut all = vec![(".panproject.toml", config), ("CHANGELOG.md", changelog)];
    all.extend_from_slice(files);
    for (name, content) in &all {
        let path = dir.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    }
    git(dir, &["init", "-b", "main"]);
    git(dir, &["config", "user.email", "test@test.com"]);
    git(dir, &["config", "user.name", "Test User"]);
    git(dir, &["add", "."]);
    git(dir, &["commit", "-m", "initial"]);
    let head = git(dir, &["rev-parse", "HEAD"]);
    git(dir, &["tag", "v0.1.1"]);

    let error = engine::run::<_, _, NativeSystem>(vec![
        "panrelease".to_string(),
        "--path".to_string(),
        dir.to_string_lossy().to_string(),
        "release".to_string(),
        "patch".to_string(),
    ])
    .unwrap_err();

    let message = format!("{error:#}");
    assert!(message.contains(expected), "unexpected error: {message}");
    // A clean tree also proves no manifest or changelog was written and no hook ran.
    assert_eq!(
        git(dir, &["status", "--porcelain", "--untracked-files=all"]),
        ""
    );
    assert_eq!(git(dir, &["rev-parse", "HEAD"]), head);
    assert_eq!(git(dir, &["tag"]), "v0.1.1");
}

fn assert_bad_module_fails(bad: &str, files: &[(&str, &str)], expected: &str) {
    let config = format!("{GOOD}\n[modules.bad]\npath = \"bad\"\n{bad}");
    let mut all = vec![("good/version.json", VERSION)];
    all.extend_from_slice(files);
    assert_preflight_fails(&config, &all, expected);
}

#[test]
fn single_npm_module_without_lockfile() {
    assert_preflight_fails(
        "[modules.root]\npath = \".\"\npackageManager = \"Npm\"\n\
         [modules.root.hooks.after_rel]\nmark = [\"touch\", \"hook-ran\"]\n",
        &[("package.json", VERSION)],
        "lockfile",
    );
}

#[test]
fn second_npm_module_without_lockfile() {
    assert_bad_module_fails(
        "packageManager = \"Npm\"\n",
        &[("bad/package.json", VERSION)],
        "lockfile",
    );
}

#[test]
fn second_module_with_malformed_manifest() {
    assert_bad_module_fails(
        "packageManager = \"Generic\"\nfile = \"v.json\"\nformat = \"json\"\nversionField = \"version\"\n",
        &[("bad/v.json", r#"{"version": "0.1.0""#)],
        "JSON",
    );
}

#[test]
fn second_cargo_module_without_package_table() {
    assert_bad_module_fails(
        "packageManager = \"Cargo\"\n",
        &[("bad/Cargo.toml", "[workspace]\nmembers = []\n")],
        "[package]",
    );
}

#[test]
fn second_module_with_empty_hook() {
    assert_bad_module_fails(
        "packageManager = \"Gradle\"\n[modules.bad.hooks.after_rel]\nbroken = []\n",
        &[("bad/gradle.properties", "version=0.1.0\n")],
        "broken",
    );
}

#[test]
fn second_module_with_unavailable_hook_command() {
    assert_bad_module_fails(
        "packageManager = \"Gradle\"\n[modules.bad.hooks.after_rel]\nbroken = [\"panrelease-no-such-command\"]\n",
        &[("bad/gradle.properties", "version=0.1.0\n")],
        "panrelease-no-such-command",
    );
}

#[test]
fn existing_templated_tag_stops_release_before_hooks() {
    assert_preflight_fails(
        &format!(
            r#"[vcs]
software = "Git"
tag_template = "v{{{{version}}}}"
{GOOD}"#
        ),
        &[("good/version.json", VERSION)],
        "v0.1.1' already exists",
    );
}

#[test]
fn tag_cannot_be_nested_under_an_existing_tag() {
    assert_preflight_fails(
        &format!(
            r#"[vcs]
software = "Git"
tag_template = "v0.1.1/build"
{GOOD}"#
        ),
        &[("good/version.json", VERSION)],
        "conflicts with existing tag",
    );
}

#[test]
fn invalid_tag_stops_release_before_hooks() {
    assert_preflight_fails(
        &format!(
            r#"[vcs]
software = "Git"
tag_template = "invalid tag"
{GOOD}"#
        ),
        &[("good/version.json", VERSION)],
        "Invalid Git tag",
    );
}

#[test]
fn main_cargo_workspace_without_package_returns_error_instead_of_panicking() {
    assert_preflight_fails(
        "[modules.root]\npath = \".\"\npackageManager = \"Cargo\"\n",
        &[("Cargo.toml", "[workspace]\nmembers = []\n")],
        "cannot find [package] table",
    );
}

#[test]
fn trailing_data_in_json_manifest() {
    assert_bad_module_fails(
        "packageManager = \"Generic\"\nfile = \"v.json\"\nformat = \"json\"\nversionField = \"version\"\n",
        &[("bad/v.json", r#"{"version": "0.1.0"} junk"#)],
        "trailing data",
    );
}

#[test]
fn missing_version_in_gradle_module() {
    assert_bad_module_fails(
        "packageManager = \"Gradle\"\n",
        &[("bad/gradle.properties", "name=demo\n")],
        "Could not find version",
    );
}
