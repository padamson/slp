use std::path::Path;

/// The `source` of every `Cargo.lock` package named `name` (`None` for a
/// path dependency or a `[patch]` to a local checkout).
fn sources(lock: &toml::Table, name: &str) -> Vec<Option<String>> {
    lock["package"]
        .as_array()
        .expect("Cargo.lock has a package array")
        .iter()
        .filter(|p| p["name"].as_str() == Some(name))
        .map(|p| p.get("source").and_then(|s| s.as_str()).map(str::to_owned))
        .collect()
}

#[test]
fn the_cli_and_the_stories_lock_to_one_theoria_source() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../Cargo.lock");
    let lock: toml::Table = std::fs::read_to_string(path)
        .expect("read the workspace Cargo.lock")
        .parse()
        .expect("Cargo.lock is TOML");

    let cli = sources(&lock, "theoria-cli");
    assert_eq!(cli.len(), 1, "one theoria-cli in Cargo.lock: {cli:?}");
    assert_eq!(
        sources(&lock, "theoria"),
        cli,
        "write `theoria` and `theoria-cli` alike in the root Cargo.toml's [workspace.dependencies]"
    );
}
