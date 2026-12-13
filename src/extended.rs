use serde::Serialize;
use serde_json::Value;
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::Path;
use std::process::Command;
use std::time::Duration;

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

fn listener_process(port: u16) -> Option<(u32, String)> {
    let output = Command::new("lsof")
        .args(["-nP"])
        .arg(format!("-iTCP:{port}"))
        .args(["-sTCP:LISTEN", "-t"])
        .output()
        .ok()?;

    let pid = String::from_utf8_lossy(&output.stdout)
        .lines()
        .next()?
        .trim()
        .parse::<u32>()
        .ok()?;

    let name = Command::new("ps")
        .args(["-p", &pid.to_string(), "-o", "comm="])
        .output()
        .ok()
        .filter(|result| result.status.success())
        .map(|result| String::from_utf8_lossy(&result.stdout).trim().to_string())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "unknown".to_string());

    Some((pid, name))
}

fn service_reachable(port: u16) -> bool {
    TcpStream::connect_timeout(
        &SocketAddr::from(([127, 0, 0, 1], port)),
        Duration::from_millis(150),
    )
    .is_ok()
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

    let package_path = root.join("package.json");
    if let Ok(text) = std::fs::read_to_string(&package_path)
        && let Ok(manifest) = serde_json::from_str::<Value>(&text)
        && let Some(scripts) = manifest.get("scripts").and_then(Value::as_object)
    {
        let available: Vec<&str> = ["dev", "build", "test", "lint"]
            .iter()
            .copied()
            .filter(|name| scripts.contains_key(*name))
            .collect();

        let missing: Vec<&str> = ["build", "test", "lint"]
            .iter()
            .copied()
            .filter(|name| !scripts.contains_key(*name))
            .collect();

        findings.push(finding(
            false,
            "build",
            "npm project scripts inspected",
            format!(
                "Available common scripts: {}. Missing common scripts: {}.",
                if available.is_empty() {
                    "none".to_string()
                } else {
                    available.join(", ")
                },
                if missing.is_empty() {
                    "none".to_string()
                } else {
                    missing.join(", ")
                }
            ),
            "Add build, test, and lint scripts where they are relevant to the project.",
        ));
    }

    let tsconfig = root.join("tsconfig.json");
    if tsconfig.exists() {
        match std::fs::read_to_string(&tsconfig)
            .ok()
            .and_then(|text| serde_json::from_str::<Value>(&text).ok())
        {
            Some(config) => {
                if config
                    .get("compilerOptions")
                    .and_then(|options| options.get("strict"))
                    == Some(&Value::Bool(false))
                {
                    findings.push(finding(
                        true,
                        "configuration",
                        "TypeScript strict mode is disabled",
                        "tsconfig.json explicitly sets compilerOptions.strict to false."
                            .to_string(),
                        "Consider enabling strict mode and resolving the resulting type errors.",
                    ));
                } else {
                    findings.push(finding(
                        false,
                        "configuration",
                        "TypeScript configuration is valid JSON",
                        "tsconfig.json was parsed successfully.".to_string(),
                        "No action required.",
                    ));
                }
            }
            None => findings.push(finding(
                true,
                "configuration",
                "TypeScript configuration could not be parsed",
                "tsconfig.json exists but is not valid JSON.".to_string(),
                "Correct the JSON syntax in tsconfig.json.",
            )),
        }
    }

    if root.join(".git").exists() && !root.join(".gitignore").exists() {
        findings.push(finding(
            true,
            "configuration",
            "Git repository has no root .gitignore",
            "A Git repository was detected without a root .gitignore file.".to_string(),
            "Add appropriate ignore rules for build output, dependencies, local configuration, and secrets.",
        ));
    }

    let has_dockerfile = ["Dockerfile", "dockerfile", "Containerfile"]
        .iter()
        .any(|name| root.join(name).exists());

    if has_dockerfile {
        match Command::new("docker").arg("--version").output() {
            Ok(output) if output.status.success() => findings.push(finding(
                false,
                "build",
                "Container tooling is available",
                "A container build file and Docker CLI were detected.".to_string(),
                "No action required.",
            )),
            _ => findings.push(finding(
                true,
                "build",
                "Container build file detected but Docker is unavailable",
                "A Dockerfile or Containerfile exists, but docker --version failed.".to_string(),
                "Install Docker or make the Docker CLI available in PATH.",
            )),
        }
    }

    let service_ports = [
        (3000, "development server"),
        (3001, "development server"),
        (4000, "application server"),
        (5000, "application server"),
        (5173, "Vite development server"),
        (8000, "application server"),
        (8080, "HTTP service"),
        (5432, "PostgreSQL"),
        (6379, "Redis"),
        (27017, "MongoDB"),
    ];

    for (port, service) in service_ports {
        if service_reachable(port) {
            let process = listener_process(port);
            let detail = match process {
                Some((pid, name)) => format!(
                    "{service} is accepting TCP connections on 127.0.0.1:{port}. Process: {name}; PID: {pid}."
                ),
                None => format!(
                    "{service} is accepting TCP connections on 127.0.0.1:{port}, but its owning process could not be identified."
                ),
            };

            findings.push(finding(
                false,
                "services",
                "Local service is responding",
                detail,
                "No action required unless this service is unexpected.",
            ));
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
