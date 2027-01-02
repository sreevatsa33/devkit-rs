use serde::Serialize;
use serde_json::{Map, Value};
use std::collections::HashSet;
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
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

fn listener_process(address: SocketAddr) -> Option<(u32, String)> {
    let family = if address.is_ipv4() { 4 } else { 6 };
    let port = address.port();
    let output = Command::new("lsof")
        .args(["-nP"])
        .arg(format!("-i{family}TCP:{port}"))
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

fn reachable_loopbacks(port: u16) -> impl Iterator<Item = SocketAddr> {
    [
        SocketAddr::from(([127, 0, 0, 1], port)),
        SocketAddr::from((std::net::Ipv6Addr::LOCALHOST, port)),
    ]
    .into_iter()
    .filter(|address| TcpStream::connect_timeout(address, Duration::from_millis(150)).is_ok())
}

pub(crate) const ENV_FILES: &[&str] = &[
    ".env",
    ".env.local",
    ".env.development",
    ".env.development.local",
    ".env.test",
    ".env.test.local",
    ".env.staging",
    ".env.staging.local",
    ".env.production",
    ".env.production.local",
];

fn conventional_port_usage(port: u16) -> Option<&'static str> {
    match port {
        3000 | 3001 => Some("commonly used by development servers"),
        4000 | 5000 | 8000 => Some("commonly used by application servers"),
        5173 => Some("commonly used by Vite development servers"),
        8080 => Some("commonly used by HTTP services"),
        5432 => Some("commonly used by PostgreSQL"),
        6379 => Some("commonly used by Redis"),
        27017 => Some("commonly used by MongoDB"),
        _ => None,
    }
}

const MAX_TSCONFIG_EXTENDS_DEPTH: usize = 32;

fn resolve_extends_path(base_dir: &Path, extends_value: &str) -> Option<PathBuf> {
    let trimmed = extends_value.trim();
    if trimmed.is_empty() || !Path::new(trimmed).is_relative() {
        return None;
    }

    let candidate = base_dir.join(trimmed);
    if candidate.is_file() {
        return Some(candidate);
    }

    if candidate.extension().is_none() {
        let with_json = base_dir.join(format!("{trimmed}.json"));
        if with_json.is_file() {
            return Some(with_json);
        }
    }

    if candidate.is_dir() {
        let dir_tsconfig = candidate.join("tsconfig.json");
        if dir_tsconfig.is_file() {
            return Some(dir_tsconfig);
        }
    }

    None
}

fn resolve_tsconfig_compiler_options(
    path: &Path,
    config: &Value,
    active: &mut HashSet<PathBuf>,
    depth: usize,
) -> Map<String, Value> {
    let mut merged = Map::new();
    if depth >= MAX_TSCONFIG_EXTENDS_DEPTH {
        return merged;
    }

    let canonical = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    if !active.insert(canonical.clone()) {
        return merged;
    }

    let base_dir = path.parent().unwrap_or_else(|| Path::new("."));
    let extends_entries: Vec<&str> = match config.get("extends") {
        Some(Value::String(single)) => vec![single.as_str()],
        Some(Value::Array(list)) => list.iter().filter_map(Value::as_str).collect(),
        _ => Vec::new(),
    };

    for entry in extends_entries {
        if let Some(parent_path) = resolve_extends_path(base_dir, entry)
            && let Ok(text) = std::fs::read_to_string(&parent_path)
            && let Ok(parent_config) = serde_json::from_str::<Value>(&text)
        {
            let parent_options =
                resolve_tsconfig_compiler_options(&parent_path, &parent_config, active, depth + 1);
            for (key, value) in parent_options {
                merged.insert(key, value);
            }
        }
    }

    if let Some(own_options) = config.get("compilerOptions").and_then(Value::as_object) {
        for (key, value) in own_options {
            merged.insert(key.clone(), value.clone());
        }
    }

    active.remove(&canonical);
    merged
}

pub fn run(root: &Path) -> Vec<ExtraFinding> {
    let mut findings = Vec::new();

    if let Ok(text) = std::fs::read_to_string(root.join("package.json"))
        && let Ok(manifest) = serde_json::from_str::<Value>(&text)
    {
        let mut missing = Vec::new();

        for section in ["dependencies", "devDependencies"] {
            if let Some(dependencies) = manifest.get(section).and_then(Value::as_object) {
                for name in dependencies.keys() {
                    if !root.join("node_modules").join(name).exists() {
                        missing.push(name.clone());
                    }
                }
            }
        }

        if missing.is_empty() {
            if manifest.get("dependencies").is_some() || manifest.get("devDependencies").is_some() {
                findings.push(finding(
                    false,
                    "dependencies",
                    "Required npm packages are installed",
                    "All checked required direct dependencies were found in node_modules. Optional dependencies were not evaluated.".to_string(),
                    "No action required.",
                ));
            }
        } else {
            findings.push(finding(
                true,
                "dependencies",
                "Required npm packages are missing locally",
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
                let direct_strict = config
                    .get("compilerOptions")
                    .and_then(|options| options.get("strict"))
                    .cloned();
                let mut active = HashSet::new();
                let resolved_options =
                    resolve_tsconfig_compiler_options(&tsconfig, &config, &mut active, 0);

                if resolved_options.get("strict") == Some(&Value::Bool(false)) {
                    let detail = if direct_strict == Some(Value::Bool(false)) {
                        "tsconfig.json explicitly sets compilerOptions.strict to false.".to_string()
                    } else {
                        "tsconfig.json inherits compilerOptions.strict: false via extends."
                            .to_string()
                    };

                    findings.push(finding(
                        true,
                        "configuration",
                        "TypeScript strict mode is disabled",
                        detail,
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

    let monitored_ports = [3000, 3001, 4000, 5000, 5173, 8000, 8080, 5432, 6379, 27017];

    for port in monitored_ports {
        for address in reachable_loopbacks(port) {
            let process_detail = match listener_process(address) {
                Some((pid, name)) => format!(" Process: {name}; PID: {pid}."),
                None => " The owning process could not be identified.".to_string(),
            };

            let convention_detail = conventional_port_usage(port)
                .map(|usage| format!(" This port is {usage}."))
                .unwrap_or_default();

            let detail = format!(
                "A TCP connection to {address} succeeded.{process_detail}{convention_detail} The application protocol and service identity were not verified."
            );

            findings.push(finding(
                false,
                "services",
                "Local TCP listener detected",
                detail,
                "Verify that the listening process is expected if this port is in use.",
            ));
        }
    }

    let tracked = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["ls-files", "-z", "--"])
        .args(ENV_FILES)
        .output()
        .ok()
        .filter(|output| output.status.success())
        .map(|output| output.stdout)
        .unwrap_or_default();
    let tracked: Vec<_> = ENV_FILES
        .iter()
        .copied()
        .filter(|name| {
            tracked
                .split(|&byte| byte == 0)
                .any(|path| path == name.as_bytes())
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
    } else if ENV_FILES.iter().any(|name| root.join(name).is_file()) {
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
    fn identifies_conventional_port_usage_without_claiming_service_identity() {
        assert_eq!(
            conventional_port_usage(5432),
            Some("commonly used by PostgreSQL")
        );
        assert_eq!(
            conventional_port_usage(5173),
            Some("commonly used by Vite development servers")
        );
        assert_eq!(conventional_port_usage(4567), None);
    }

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
                .any(|item| item.title == "Required npm packages are missing locally")
        );
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn does_not_report_missing_optional_dependencies() {
        let root = std::env::temp_dir().join(format!("devkit-optional-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("node_modules").join("required-package")).unwrap();
        std::fs::write(
            root.join("package.json"),
            r#"{"dependencies":{"required-package":"^1.0.0"},"optionalDependencies":{"optional-package":"^1.0.0"}}"#,
        )
        .unwrap();

        let findings = run(&root);

        assert!(
            findings
                .iter()
                .any(|item| item.title == "Required npm packages are installed")
        );
        assert!(
            !findings
                .iter()
                .any(|item| item.title == "Required npm packages are missing locally")
        );

        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn detects_loopback_addresses() {
        for host in ["127.0.0.1", "::1"] {
            let listener = match TcpListener::bind((host, 0)) {
                Ok(listener) => listener,
                Err(_) if host == "::1" => continue,
                Err(error) => panic!("{error}"),
            };
            let address = listener.local_addr().unwrap();
            assert!(reachable_loopbacks(address.port()).any(|a| a == address));
        }
    }

    #[test]
    fn detects_tracked_test_environment_without_templates() {
        let root = std::env::temp_dir().join(format!("devkit-env-{}", std::process::id()));
        std::fs::create_dir(&root).unwrap();
        for file in [".env.test", ".env.example", ".env.testing.txt"] {
            std::fs::write(root.join(file), "private").unwrap();
        }
        for args in [vec!["init", "-q"], vec!["add", "-f", "."]] {
            assert!(
                Command::new("git")
                    .current_dir(&root)
                    .args(args)
                    .status()
                    .unwrap()
                    .success()
            );
        }
        let findings = run(&root);
        std::fs::remove_dir_all(root).unwrap();
        assert!(findings.iter().any(|f| f.warning
            && f.detail == "Tracked environment files: .env.test. Their contents were not read."));
    }

    #[test]
    fn reports_port_availability() {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let port = listener.local_addr().unwrap().port();

        let results = ports(&[port]);

        assert_eq!(results.len(), 1);
        assert!(!results[0].available);

        drop(listener);

        let results = ports(&[0]);

        assert_eq!(results.len(), 1);
        assert!(results[0].available);
    }

    #[test]
    fn removes_duplicate_port_checks() {
        let results = ports(&[0, 0]);
        assert_eq!(results.len(), 1);
    }

    fn temp_fixture_dir(name: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("devkit-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        root
    }

    #[test]
    fn detects_inherited_strict_false_from_tsconfig_extends() {
        let root = temp_fixture_dir("tsconfig-d06");
        std::fs::write(
            root.join("tsconfig.base.json"),
            r#"{"compilerOptions":{"strict":false}}"#,
        )
        .unwrap();
        std::fs::write(
            root.join("tsconfig.json"),
            r#"{"extends":"./tsconfig.base.json"}"#,
        )
        .unwrap();

        let findings = run(&root);
        let strict_finding = findings
            .iter()
            .find(|item| item.title == "TypeScript strict mode is disabled");

        assert!(strict_finding.is_some());
        assert!(strict_finding.unwrap().warning);
        assert_eq!(
            strict_finding.unwrap().detail,
            "tsconfig.json inherits compilerOptions.strict: false via extends."
        );

        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn allows_root_tsconfig_to_override_inherited_strict_false() {
        let root = temp_fixture_dir("tsconfig-override");
        std::fs::write(
            root.join("tsconfig.base.json"),
            r#"{"compilerOptions":{"strict":false}}"#,
        )
        .unwrap();
        std::fs::write(
            root.join("tsconfig.json"),
            r#"{"extends":"./tsconfig.base.json","compilerOptions":{"strict":true}}"#,
        )
        .unwrap();

        let findings = run(&root);

        assert!(
            !findings
                .iter()
                .any(|item| item.title == "TypeScript strict mode is disabled")
        );
        assert!(
            findings
                .iter()
                .any(|item| item.title == "TypeScript configuration is valid JSON")
        );

        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn resolves_nested_relative_tsconfig_extends_chain() {
        let root = temp_fixture_dir("tsconfig-nested");
        std::fs::create_dir_all(root.join("config")).unwrap();
        std::fs::create_dir_all(root.join("shared")).unwrap();
        std::fs::write(
            root.join("shared").join("strict.json"),
            r#"{"compilerOptions":{"strict":false}}"#,
        )
        .unwrap();
        std::fs::write(
            root.join("config").join("base.json"),
            r#"{"extends":"../shared/strict"}"#,
        )
        .unwrap();
        std::fs::write(
            root.join("tsconfig.json"),
            r#"{"extends":"./config/base.json"}"#,
        )
        .unwrap();

        let findings = run(&root);
        assert!(
            findings
                .iter()
                .any(|item| item.title == "TypeScript strict mode is disabled")
        );

        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn handles_cyclic_tsconfig_extends_without_infinite_loop() {
        let root = temp_fixture_dir("tsconfig-cycle");
        std::fs::write(
            root.join("tsconfig.base.json"),
            r#"{"extends":"./tsconfig.json"}"#,
        )
        .unwrap();
        std::fs::write(
            root.join("tsconfig.json"),
            r#"{"extends":"./tsconfig.base.json"}"#,
        )
        .unwrap();

        let findings = run(&root);
        assert!(
            findings
                .iter()
                .any(|item| item.title == "TypeScript configuration is valid JSON")
        );

        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn preserves_valid_tsconfig_when_extends_target_is_missing() {
        let root = temp_fixture_dir("tsconfig-missing-extends");
        std::fs::write(
            root.join("tsconfig.json"),
            r#"{"extends":"@tsconfig/node20/tsconfig.json"}"#,
        )
        .unwrap();

        let findings = run(&root);
        assert!(
            findings
                .iter()
                .any(|item| item.title == "TypeScript configuration is valid JSON")
        );

        std::fs::remove_dir_all(root).unwrap();
    }
}
