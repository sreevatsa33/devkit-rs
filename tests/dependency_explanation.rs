use serde_json::{Value, json};
use std::{fs, process::Command};

fn explain(case: &str, declared: Value, locked: Value) -> String {
    let path = std::env::temp_dir().join(format!("devkit-{case}-{}", std::process::id()));
    fs::create_dir(&path).unwrap();
    let manifest = json!({"dependencies": declared});
    let lock = json!({"lockfileVersion": 3, "packages": {"": {"dependencies": locked}}});
    fs::write(path.join("package.json"), manifest.to_string()).unwrap();
    fs::write(path.join("package-lock.json"), lock.to_string()).unwrap();

    // A mismatch must be explainable even without an Ollama executable.
    let output = Command::new(env!("CARGO_BIN_EXE_devkit"))
        .args(["diagnose", "--json", "--ai", "--path"])
        .arg(&path)
        .env("PATH", &path)
        .output()
        .unwrap();
    fs::remove_dir_all(path).unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );

    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    let explanation = report["ai_explanation"].as_str().unwrap();
    for finding in report["findings"].as_array().unwrap() {
        if finding["severity"] == "warning" {
            assert!(explanation.contains(finding["detail"].as_str().unwrap()));
            assert!(explanation.contains(finding["recommendation"].as_str().unwrap()));
        }
    }
    explanation.to_owned()
}

#[test]
fn explains_manifest_only_dependency() {
    let text = explain("manifest-only", json!({"chalk": "1.0.0"}), json!({}));
    assert!(text.contains("Missing from package-lock.json: chalk."));
}

#[test]
fn explains_lockfile_only_dependency() {
    let text = explain("lockfile-only", json!({}), json!({"left-pad": "1.0.0"}));
    assert!(text.contains("Present in the lockfile root but absent from package.json: left-pad."));
}

#[test]
fn preserves_both_directions_for_scoped_names_with_a_shared_prefix() {
    let text = explain(
        "both-directions",
        json!({"@demo/core": "1.0.0"}),
        json!({"@demo/core-utils": "1.0.0"}),
    );
    assert!(text.contains("Missing from package-lock.json: @demo/core."));
    assert!(
        text.contains(
            "Present in the lockfile root but absent from package.json: @demo/core-utils."
        )
    );
}
