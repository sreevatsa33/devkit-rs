use serde_json::Value;
use std::{fs, path::Path, process::Command};

fn run(root: &Path, args: &[&str], code: i32) -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_devkit"))
        .current_dir(root)
        .args(args)
        .output()
        .unwrap();
    assert_eq!(
        out.status.code(),
        Some(code),
        "{args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

#[test]
fn baseline_lifecycle() {
    let root = std::env::temp_dir().join(format!("devkit-lifecycle-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    assert!(
        Command::new("git")
            .current_dir(&root)
            .args(["init", "-q"])
            .status()
            .unwrap()
            .success()
    );
    fs::write(root.join(".gitignore"), "").unwrap();
    let file = root.join(".devkit-baseline.json");
    let check = || run(&root, &["baseline", "check"], 0);
    let update = || run(&root, &["baseline", "update"], 0);
    run(&root, &["baseline", "check"], 2);
    run(&root, &["baseline", "update", "typo"], 2);
    assert!(!file.exists());
    update();
    assert!(check().contains("Current warnings: 0"));
    let env = root.join(".env");
    fs::write(&env, "PLACEHOLDER").unwrap();
    assert!(
        Command::new("git")
            .current_dir(&root)
            .args(["add", "-f", ".env"])
            .status()
            .unwrap()
            .success()
    );
    run(&root, &["baseline", "check"], 2);
    update();
    let saved = fs::read(&file).unwrap();
    assert!(check().contains("refingerprinted findings: 0"));
    fs::rename(env, root.join(".env.test")).unwrap();
    assert!(
        Command::new("git")
            .current_dir(&root)
            .args(["add", "-A", "-f"])
            .status()
            .unwrap()
            .success()
    );
    assert!(check().contains("refingerprinted findings: 1"));
    assert!(
        Command::new("git")
            .current_dir(&root)
            .args(["rm", "--cached", ".env.test"])
            .status()
            .unwrap()
            .success()
    );
    assert!(check().contains("Current warnings: 0"));
    assert_eq!(saved, fs::read(&file).unwrap());
    fs::write(&file, "{").unwrap();
    run(&root, &["baseline", "check"], 2);
    assert_eq!(fs::read_to_string(&file).unwrap(), "{");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn incomplete_and_private_metadata() {
    let root = std::env::temp_dir().join(format!("devkit-metadata-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let report = || run(&root, &["diagnose", "--json"], 0);
    let manifest = root.join("package.json");
    fs::write(&manifest, "[]").unwrap();
    assert!(report().contains("Invalid package.json"));
    fs::write(manifest,r#"{"dependencies":{"demo":"https://private-marker@example.invalid/pkg"},"optionalDependencies":{"demo":"*"}}"#).unwrap();
    fs::write(root.join("package-lock.json"),r#"{"lockfileVersion":3,"packages":{"":{"dependencies":{"demo":"*"}},"node_modules/demo":{"version":"1.0.0"}}}"#).unwrap();
    let json = report();
    assert!(!json.contains("private-marker"));
    assert!(!json.contains("missing locally"));
    assert!(json.contains("ranges could not be evaluated"));
    assert!(serde_json::from_str::<Value>(&json).unwrap()["issues"].is_array());
    fs::remove_dir_all(root).unwrap();
}
