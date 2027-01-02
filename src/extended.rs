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

pub fn run(root: &Path) -> Vec<ExtraFinding> {
    let mut findings = Vec::new();

    if let Ok(text) = crate::read_config(root.join("package.json"))
        && let Ok(manifest) = serde_json::from_str::<Value>(&text)
    {
        if crate::valid_dependencies(&manifest)
            && ![".pnp.cjs", ".pnp.js"]
                .iter()
                .any(|file| root.join(file).exists())
        {
            let mut missing = std::collections::BTreeSet::new();
            let mut checked = 0;

            for section in ["dependencies", "devDependencies"] {
                if let Some(dependencies) = manifest.get(section).and_then(Value::as_object) {
                    for name in dependencies.keys() {
                        if manifest
                            .get("optionalDependencies")
                            .and_then(|deps| deps.get(name))
                            .is_some()
                        {
                            continue;
                        }
                        checked += 1;
                        if !root.join("node_modules").join(name).is_dir() {
                            missing.insert(name.clone());
                        }
                    }
                }
            }

            if missing.is_empty() {
                if checked > 0 {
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
                    format!(
                        "Missing packages: {}.",
                        missing.into_iter().collect::<Vec<_>>().join(", ")
                    ),
                    "Run npm install and inspect any installation errors.",
                ));
            }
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
                            crate::npm_semver::RangeResult::Unsupported(_) => findings.push(finding(
                                false,
                                "runtime",
                                "Node.js engine requirement could not be evaluated",
                                "Unsupported range or runtime version.".into(),
                                "Check the Node.js engine requirement manually; this evaluator supports a subset of npm semver.",
                            )),
                        }
                }
                _ => findings.push(finding(
                    true,
                    "runtime",
                    "Could not check the Node.js engine requirement",
                    "The project declares a Node.js requirement, but node --version failed.".into(),
                    "Install Node.js and ensure it is available in PATH.",
                )),
            }
        }
    }

    let package_path = root.join("package.json");
    if let Ok(text) = crate::read_config(&package_path)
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
                    missing.into_iter().collect::<Vec<_>>().join(", ")
                }
            ),
            "Add build, test, and lint scripts where they are relevant to the project.",
        ));
    }

    let tsconfig = root.join("tsconfig.json");
    if tsconfig.exists() {
        match crate::read_config(&tsconfig)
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
                false,
                "configuration",
                "TypeScript configuration could not be parsed",
                "Could not read tsconfig.json as strict JSON. Comments and trailing commas are not supported.".to_string(),
                "Verify the effective configuration with TypeScript.",
            )),
        }
    }

    if root.join(".git").exists() && !root.join(".gitignore").is_file() {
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
        .any(|name| root.join(name).is_file());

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
                Some((pid, name)) => format!(" Possible process: {name}; PID: {pid}."),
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
        .map(|output| output.stdout);
    let tracking_known = tracked.is_some();
    let tracked = tracked.unwrap_or_default();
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
            if tracking_known {
                "No listed environment files were tracked.".into()
            } else {
                "Git tracking status unknown.".into()
            },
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
            // A wildcard listener can coexist with a specific bind on macOS.
            let address = SocketAddr::from(([127, 0, 0, 1], port));
            let available = TcpStream::connect_timeout(&address, Duration::from_millis(150))
                .is_err()
                && TcpListener::bind(address).is_ok();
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
    fn wildcard_listener_is_unavailable() {
        let socket = TcpListener::bind(("0.0.0.0", 0)).unwrap();
        assert!(!ports(&[socket.local_addr().unwrap().port()])[0].available);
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
}
