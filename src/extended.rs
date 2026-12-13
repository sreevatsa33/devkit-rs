use serde::Serialize;
use serde_json::Value;
use std::net::TcpListener;
use std::path::Path;
use std::process::Command;

pub struct ExtraFinding {
    pub warning: bool,
    pub category: String,
    pub title: String,
    pub detail: String,
    pub recommendation: String,
}

fn finding(
    warning: bool,
    category: &str,
    title: &str,
    detail: String,
    recommendation: &str,
) -> ExtraFinding {
    ExtraFinding {
        warning,
        category: category.to_string(),
        title: title.to_string(),
        detail,
        recommendation: recommendation.to_string(),
    }
}

pub fn run(root: &Path) -> Vec<ExtraFinding> {
    let mut findings = Vec::new();

    if let Ok(text) = std::fs::read_to_string(root.join("package.json"))
        && let Ok(manifest) = serde_json::from_str::<Value>(&text)
    {
        let mut missing = Vec::new();

        for section in ["dependencies", "devDependencies", "optionalDependencies"] {
            if let Some(dependencies) = manifest.get(section).and_then(Value::as_object) {
                for name in dependencies.keys() {
                    if !root.join("node_modules").join(name).exists() {
                        missing.push(name.clone());
                    }
                }
            }
        }

        if missing.is_empty() {
            if manifest.get("dependencies").is_some()
                || manifest.get("devDependencies").is_some()
                || manifest.get("optionalDependencies").is_some()
            {
                findings.push(finding(
                    false,
                    "dependencies",
                    "Declared npm packages are installed",
                    "All checked direct dependencies were found in node_modules.".to_string(),
                    "No action required.",
                ));
            }
        } else {
            findings.push(finding(
                true,
                "dependencies",
                "Declared npm packages are missing locally",
                format!("Missing packages: {}.", missing.join(", ")),
                "Run npm install and inspect any installation errors.",
            ));
        }

        if let Some(required) = manifest
            .get("engines")
            .and_then(|v| v.get("node"))
            .and_then(Value::as_str)
        {
            match Command::new("node").arg("--version").output() {
                    Ok(output) if output.status.success() => {
                        let version = String::from_utf8_lossy(&output.stdout).trim().to_string();
                        match crate::npm_semver::satisfies(&version, required) {
                            crate::npm_semver::RangeResult::Matches => findings.push(finding(
                                false,
                                "runtime",
                                "Node.js satisfies the declared engine requirement",
                                format!("Installed {version}; required {required}."),
                                "No action required.",
                            )),
                            crate::npm_semver::RangeResult::DoesNotMatch => findings.push(finding(
                                true,
                                "runtime",
                                "Node.js does not satisfy the declared engine requirement",
                                format!("Installed {version}; required {required}."),
                                "Install a compatible Node.js version or update the project's engine requirement.",
                            )),
                            crate::npm_semver::RangeResult::Unsupported(reason) => findings.push(finding(
                                false,
                                "runtime",
                                "Node.js engine requirement could not be evaluated",
                                format!("Requirement {required}: {reason}."),
                                "Check the Node.js engine requirement manually; this evaluator supports a subset of npm semver.",
                            )),
                        }
                    }
                    _ => findings.push(finding(
                        true,
                        "runtime",
                        "Could not check the Node.js engine requirement",
                        format!("The project declares Node.js requirement {required}, but node --version failed."),
                        "Install Node.js and ensure it is available in PATH.",
                    )),
                }
        }
    }

    let sensitive_files = [
        ".env",
        ".env.local",
        ".env.production",
        ".env.development.local",
    ];
    let tracked: Vec<&str> = sensitive_files
        .iter()
        .copied()
        .filter(|name| {
            Command::new("git")
                .arg("-C")
                .arg(root)
                .args(["ls-files", "--error-unmatch", "--"])
                .arg(name)
                .output()
                .map(|output| output.status.success())
                .unwrap_or(false)
        })
        .collect();

    if !tracked.is_empty() {
        findings.push(finding(
            true,
            "security",
            "Environment files are tracked by Git",
            format!("Tracked environment files: {}. Their contents were not read.", tracked.join(", ")),
            "Remove secrets from version control, rotate exposed credentials, and add appropriate environment files to .gitignore.",
        ));
    } else if sensitive_files.iter().any(|name| root.join(name).exists()) {
        findings.push(finding(
            false,
            "security",
            "Local environment files detected",
            "Environment files exist and were not read. No tracked sensitive environment files were detected.".to_string(),
            "Keep local environment files excluded from version control.",
        ));
    }

    findings
}

#[derive(Serialize)]
pub struct PortStatus {
    pub port: u16,
    pub available: bool,
}

pub fn ports(requested: &[u16]) -> Vec<PortStatus> {
    let defaults = [3000, 3001, 4000, 5000, 5173, 8000, 8080, 8081, 9000];
    let selected = if requested.is_empty() {
        &defaults[..]
    } else {
        requested
    };

    let mut unique = std::collections::BTreeSet::new();
    selected
        .iter()
        .copied()
        .filter(|port| unique.insert(*port))
        .map(|port| {
            let available = TcpListener::bind(("127.0.0.1", port)).is_ok();
            PortStatus { port, available }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_missing_installed_dependency() {
        let root = std::env::temp_dir().join(format!("devkit-extra-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(
            root.join("package.json"),
            r#"{"dependencies":{"missing-package":"^1.0.0"}}"#,
        )
        .unwrap();
        let findings = run(&root);
        assert!(
            findings
                .iter()
                .any(|item| item.title == "Declared npm packages are missing locally")
        );
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn reports_port_availability() {
        let results = ports(&[0]);
        assert_eq!(results.len(), 1);
        assert!(results[0].available);
    }

    #[test]
    fn removes_duplicate_port_checks() {
        let results = ports(&[0, 0]);
        assert_eq!(results.len(), 1);
    }
}
