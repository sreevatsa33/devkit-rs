mod baseline;
mod extended;
mod intelligence;
mod npm_semver;
use clap::{Parser, Subcommand};
use serde::Serialize;
use serde_json::Value;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Parser)]
#[command(
    name = "devkit",
    version,
    about = "Inspect project configuration, dependencies and local ports"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    #[command(about = "Inspect a project and report potential development issues")]
    Diagnose {
        #[arg(short, long, default_value = ".")]
        path: PathBuf,
        /// Emit machine-readable JSON
        #[arg(long)]
        json: bool,
        /// Explain warnings with Ollama or built-in dependency guidance
        #[arg(long)]
        ai: bool,
        #[arg(long, requires = "ai", default_value = "qwen2.5:3b")]
        model: String,
    },
    /// Compare or record warnings in .devkit-baseline.json
    Baseline {
        #[command(subcommand)]
        command: baseline::Command,
    },
    /// Check TCP listeners and binds on 127.0.0.1
    Ports {
        /// TCP port to test (repeat for multiple ports)
        #[arg(short, long, value_parser = clap::value_parser!(u16).range(1..))]
        port: Vec<u16>,
        /// Emit machine-readable JSON
        #[arg(long)]
        json: bool,
    },
}

#[derive(Serialize, Clone)]
struct Finding {
    severity: Severity,
    category: String,
    title: String,
    detail: String,
    recommendation: String,
}

#[derive(Serialize, Clone, Copy)]
#[serde(rename_all = "lowercase")]
enum Severity {
    Info,
    Warning,
}

#[derive(Serialize)]
struct DiagnosticReport {
    tool: String,
    version: String,
    project_path: String,
    project_types: Vec<String>,
    findings: Vec<Finding>,
    issues: Vec<intelligence::DiagnosticIssue>,
    #[serde(skip_serializing_if = "Option::is_none")]
    ai_explanation: Option<String>,
}

fn add_finding(
    findings: &mut Vec<Finding>,
    severity: Severity,
    category: &str,
    title: &str,
    detail: String,
    recommendation: &str,
) {
    findings.push(Finding {
        severity,
        category: category.to_string(),
        title: title.to_string(),
        detail,
        recommendation: recommendation.to_string(),
    });
}

fn read_config(path: impl AsRef<Path>) -> std::io::Result<String> {
    let path = path.as_ref();
    if !path.symlink_metadata()?.is_file() {
        return Err(std::io::Error::other(
            "Expected a regular configuration file",
        ));
    }
    std::fs::read_to_string(path)
}

fn exists(root: &Path, name: &str) -> bool {
    root.join(name).exists()
}

fn has_dotnet_project(root: &Path) -> bool {
    std::fs::read_dir(root)
        .map(|entries| {
            entries.flatten().any(|entry| {
                let extension = entry
                    .path()
                    .extension()
                    .and_then(|ext| ext.to_str())
                    .unwrap_or("")
                    .to_ascii_lowercase();

                matches!(
                    extension.as_str(),
                    "csproj" | "fsproj" | "vbproj" | "sln" | "slnx"
                )
            })
        })
        .unwrap_or(false)
}

fn first_version_line(stdout: &[u8], stderr: &[u8]) -> Option<String> {
    let stdout = String::from_utf8_lossy(stdout);
    let stderr = String::from_utf8_lossy(stderr);

    stdout
        .lines()
        .chain(stderr.lines())
        .map(str::trim)
        .find(|line| !line.is_empty())
        .map(str::to_string)
}

fn command_version(program: &str, argument: &str) -> Option<String> {
    let output = Command::new(program).arg(argument).output().ok()?;

    if !output.status.success() {
        return None;
    }

    first_version_line(&output.stdout, &output.stderr)
}

fn check_runtime(findings: &mut Vec<Finding>, project_type: &str, program: &str, argument: &str) {
    match command_version(program, argument) {
        Some(version) => add_finding(
            findings,
            Severity::Info,
            "runtime",
            &format!("{project_type} runtime detected"),
            version,
            "No action required.",
        ),
        None => add_finding(
            findings,
            Severity::Warning,
            "runtime",
            &format!("{project_type} runtime not detected"),
            format!("Could not execute `{program} {argument}` successfully."),
            &format!("Install {project_type} or make sure `{program}` is available in PATH."),
        ),
    }
}

fn check_lockfile(
    root: &Path,
    findings: &mut Vec<Finding>,
    project_type: &str,
    lockfiles: &[&str],
) {
    let found = lockfiles.iter().find(|name| exists(root, name));

    match found {
        Some(name) => add_finding(
            findings,
            Severity::Info,
            "dependencies",
            &format!("{project_type} lockfile found"),
            format!("Found {name}."),
            "No action required.",
        ),
        None => add_finding(
            findings,
            Severity::Warning,
            "dependencies",
            &format!("{project_type} lockfile not found"),
            format!("No recognized lockfile found for the {project_type} project."),
            "If this project uses a lockfile, generate and commit it to improve reproducibility.",
        ),
    }
}

fn dependency_names(value: Option<&Value>) -> BTreeSet<String> {
    value
        .and_then(Value::as_object)
        .map(|dependencies| dependencies.keys().cloned().collect())
        .unwrap_or_default()
}

fn dependency_names_for_sections(value: &Value, sections: &[&str]) -> BTreeSet<String> {
    let mut names = BTreeSet::new();

    for section in sections {
        names.extend(dependency_names(value.get(section)));
    }

    names
}

fn declared_dependency_specs(value: &Value) -> Vec<(String, String, bool)> {
    let mut specs = Vec::new();

    for (section, is_peer) in [
        ("dependencies", false),
        ("devDependencies", false),
        ("optionalDependencies", false),
        ("peerDependencies", true),
    ] {
        if let Some(dependencies) = value.get(section).and_then(Value::as_object) {
            for (name, specification) in dependencies {
                if let Some(specification) = specification.as_str() {
                    specs.push((name.clone(), specification.to_string(), is_peer));
                }
            }
        }
    }

    specs
}

fn locked_dependency_version<'a>(
    lock: &'a Value,
    lock_version: u64,
    name: &str,
) -> Option<&'a str> {
    if lock_version >= 2 {
        let package_path = format!("node_modules/{name}");

        lock.get("packages")?
            .get(package_path.as_str())?
            .get("version")?
            .as_str()
    } else {
        lock.get("dependencies")?
            .get(name)?
            .get("version")?
            .as_str()
    }
}

const MISSING_FROM_LOCKFILE: &str = "Declared dependencies missing from npm lockfile";
const UNDECLARED_IN_MANIFEST: &str = "Undeclared root dependencies in npm lockfile";

fn valid_dependencies(value: &Value) -> bool {
    value.is_object()
        && [
            "dependencies",
            "devDependencies",
            "optionalDependencies",
            "peerDependencies",
        ]
        .iter()
        .all(|section| {
            value.get(section).is_none_or(|map| {
                map.as_object().is_some_and(|deps| {
                    deps.iter().all(|(name, spec)| {
                        let valid_part = |part: &str| {
                            !part.is_empty()
                                && !part.starts_with('.')
                                && part
                                    .bytes()
                                    .all(|b| b.is_ascii_alphanumeric() || b"-._~".contains(&b))
                        };
                        spec.is_string()
                            && (valid_part(name)
                                || name
                                    .strip_prefix('@')
                                    .and_then(|s| s.split_once('/'))
                                    .is_some_and(|(scope, pkg)| {
                                        valid_part(scope) && valid_part(pkg)
                                    }))
                    })
                })
            })
        })
}

fn check_node_dependency_integrity(root: &Path, findings: &mut Vec<Finding>) {
    let lockfiles = [
        "package-lock.json",
        "pnpm-lock.yaml",
        "yarn.lock",
        "bun.lock",
        "bun.lockb",
    ];

    let found: Vec<&str> = lockfiles
        .iter()
        .copied()
        .filter(|name| exists(root, name))
        .collect();

    if found.len() > 1 {
        add_finding(
            findings,
            Severity::Warning,
            "dependencies",
            "Multiple Node.js lockfiles detected",
            format!("Found: {}.", found.join(", ")),
            "Choose one package manager and remove obsolete lockfiles after reviewing the project.",
        );
    }

    let manifest_text = match read_config(root.join("package.json")) {
        Ok(content) => content,
        Err(error) => {
            add_finding(
                findings,
                Severity::Warning,
                "dependencies",
                "Could not read package.json",
                error.to_string(),
                "Check that package.json exists and is readable.",
            );
            return;
        }
    };

    let manifest: Value = match serde_json::from_str(&manifest_text) {
        Ok(value) => value,
        Err(error) => {
            add_finding(
                findings,
                Severity::Warning,
                "dependencies",
                "Invalid package.json",
                error.to_string(),
                "Fix the JSON syntax in package.json before auditing dependencies.",
            );
            return;
        }
    };

    if !valid_dependencies(&manifest) {
        add_finding(
            findings,
            Severity::Warning,
            "dependencies",
            "Invalid package.json",
            "Expected an object with dependency maps of package names to strings.".into(),
            "Check package.json and dependency declarations.",
        );
        return;
    }
    if !exists(root, "package-lock.json") {
        if found.is_empty() {
            add_finding(
                findings,
                Severity::Warning,
                "dependencies",
                "Node.js lockfile not found",
                "No recognized lockfile found for the Node.js project.".to_string(),
                "Generate and commit a lockfile using the package manager selected for this project.",
            );
        } else {
            add_finding(
                findings,
                Severity::Info,
                "dependencies",
                "Detailed lockfile audit not yet supported",
                format!(
                    "Detected {}. The current integrity audit supports npm package-lock.json.",
                    found.join(", ")
                ),
                "No integrity conclusion has been made for this lockfile format.",
            );
        }

        return;
    }

    let lock_text = match read_config(root.join("package-lock.json")) {
        Ok(content) => content,
        Err(error) => {
            add_finding(
                findings,
                Severity::Warning,
                "dependencies",
                "Could not read package-lock.json",
                error.to_string(),
                "Check that package-lock.json is readable.",
            );
            return;
        }
    };

    let lock: Value = match serde_json::from_str(&lock_text) {
        Ok(value) => value,
        Err(error) => {
            add_finding(
                findings,
                Severity::Warning,
                "dependencies",
                "Invalid package-lock.json",
                error.to_string(),
                "Regenerate the npm lockfile after checking the JSON syntax.",
            );
            return;
        }
    };

    let lock_version = match lock.get("lockfileVersion").and_then(Value::as_u64) {
        Some(version @ 1..=3) => version,
        Some(version) => {
            add_finding(
                findings,
                Severity::Info,
                "dependencies",
                "Unsupported npm lockfile version",
                format!(
                    "Lockfile version {version} is not supported by the current integrity audit."
                ),
                "Use an npm lockfile version supported by DEVKIT, or verify this lockfile with its package manager.",
            );
            return;
        }
        None => {
            add_finding(
                findings,
                Severity::Warning,
                "dependencies",
                "Invalid npm lockfile version",
                "package-lock.json is missing a valid integer lockfileVersion.".to_string(),
                "Regenerate package-lock.json with a supported npm version.",
            );
            return;
        }
    };

    let direct_sections = ["dependencies", "devDependencies", "optionalDependencies"];
    let declared = dependency_names_for_sections(&manifest, &direct_sections);
    let specs = declared_dependency_specs(&manifest);

    let root_package = lock
        .get("packages")
        .and_then(|packages| packages.get(""))
        .filter(|_| lock_version >= 2);
    if lock_version >= 2 && !root_package.is_some_and(valid_dependencies) {
        add_finding(
            findings,
            Severity::Warning,
            "dependencies",
            "Incomplete npm lockfile metadata",
            "Missing or malformed root package record.".into(),
            "Regenerate package-lock.json with a compatible npm version.",
        );
        return;
    }
    if lock_version == 1 && lock.get("dependencies").is_some_and(|v| !v.is_object()) {
        add_finding(
            findings,
            Severity::Warning,
            "dependencies",
            "Incomplete npm lockfile metadata",
            "Expected a dependency map.".into(),
            "Regenerate the lockfile.",
        );
        return;
    }
    let precise_root = root_package.is_some();

    let locked = if let Some(root_package) = root_package {
        dependency_names_for_sections(root_package, &direct_sections)
    } else {
        dependency_names(lock.get("dependencies"))
    };

    let mut complete = true;

    let missing: Vec<String> = declared.difference(&locked).cloned().collect();

    if !missing.is_empty() {
        complete = false;
        add_finding(
            findings,
            Severity::Warning,
            "dependencies",
            MISSING_FROM_LOCKFILE,
            format!("Missing from package-lock.json: {}.", missing.join(", ")),
            "Run npm install and review the resulting package-lock.json changes.",
        );
    }

    if precise_root {
        let undeclared: Vec<String> = locked.difference(&declared).cloned().collect();

        if !undeclared.is_empty() {
            complete = false;
            add_finding(
                findings,
                Severity::Warning,
                "dependencies",
                UNDECLARED_IN_MANIFEST,
                format!(
                    "Present in the lockfile root but absent from package.json: {}.",
                    undeclared.join(", ")
                ),
                "Review the manifest and lockfile together, then regenerate the lockfile if needed.",
            );
        }
    }

    let mut mismatches = Vec::new();
    let mut unsupported = Vec::new();
    let mut unresolved = Vec::new();
    let mut unresolved_peers = Vec::new();
    let mut checked = 0usize;

    for (name, range, is_peer) in &specs {
        let Some(locked_version) = locked_dependency_version(&lock, lock_version, name) else {
            if *is_peer {
                unresolved_peers.push(name.clone());
            } else {
                unresolved.push(name.clone());
            }
            continue;
        };

        match crate::npm_semver::satisfies(locked_version, range) {
            crate::npm_semver::RangeResult::Matches => checked += 1,
            crate::npm_semver::RangeResult::DoesNotMatch => {
                mismatches.push(format!("{name}: declared {range}, locked {locked_version}"));
            }
            crate::npm_semver::RangeResult::Unsupported(_) => {
                unsupported.push(name.clone());
            }
        }
    }

    if !unresolved_peers.is_empty() {
        complete = false;
        add_finding(
            findings,
            Severity::Info,
            "dependencies",
            "Peer dependency versions could not be evaluated",
            format!(
                "No resolved package version was found for peer dependencies: {}.",
                unresolved_peers.join(", ")
            ),
            "Peer dependencies may be supplied by the consuming environment; verify their compatibility where they are installed.",
        );
    }

    if !mismatches.is_empty() {
        complete = false;
        add_finding(
            findings,
            Severity::Warning,
            "dependencies",
            "npm dependency version mismatches",
            mismatches.join("; "),
            "Review the declared ranges and resolved versions. Run npm install if the lockfile needs updating.",
        );
    }

    if !unsupported.is_empty() {
        complete = false;
        add_finding(
            findings,
            Severity::Info,
            "dependencies",
            "Some npm dependency ranges could not be evaluated",
            unsupported.join("; "),
            "Review these ranges manually. DEVKIT does not yet support every npm semver syntax or dependency protocol.",
        );
    }

    if !unresolved.is_empty() {
        complete = false;
        add_finding(
            findings,
            Severity::Info,
            "dependencies",
            "Resolved npm dependency versions unavailable",
            format!(
                "Could not find a resolved version for: {}.",
                unresolved.join(", ")
            ),
            "Check the corresponding package records in package-lock.json.",
        );
    }

    if complete
        && mismatches.is_empty()
        && unsupported.is_empty()
        && unresolved.is_empty()
        && missing.is_empty()
    {
        add_finding(
            findings,
            Severity::Info,
            "dependencies",
            "npm dependencies match the lockfile",
            format!(
                "Checked {} direct dependency names and {} declared version ranges with available resolutions against package-lock.json (lockfile version {lock_version}).",
                declared.len(),
                checked
            ),
            "No action required.",
        );
    }
}

fn run_git(root: &Path, args: &[&str]) -> Option<String> {
    let output = Command::new("git")
        .env("GIT_OPTIONAL_LOCKS", "0")
        .args(["-c", "core.fsmonitor=false", "-C"])
        .arg(root)
        .args(args)
        .output()
        .ok()?;

    if !output.status.success() {
        return None;
    }

    Some(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

fn add_git_status_finding(findings: &mut Vec<Finding>, changes: Option<String>) {
    match changes {
        Some(changes) if changes.is_empty() => add_finding(
            findings,
            Severity::Info,
            "git",
            "Git working tree clean",
            "No tracked or untracked changes were reported.".to_string(),
            "No action required.",
        ),
        Some(changes) => {
            let count = changes.lines().count();
            add_finding(
                findings,
                Severity::Warning,
                "git",
                "Git working tree has changes",
                format!("{count} changed or untracked entries detected."),
                "Review `git status` before committing or switching branches.",
            );
        }
        None => add_finding(
            findings,
            Severity::Warning,
            "git",
            "Git working tree status unavailable",
            "The Git repository was detected, but Git inspection failed. The working-tree state is unknown.".to_string(),
            "Check that Git is available and that the repository can be inspected with `git status`.",
        ),
    }
}

fn diagnose(root: &Path) -> Result<DiagnosticReport, String> {
    let root = root
        .canonicalize()
        .map_err(|error| format!("Cannot access project path: {error}"))?;

    if !root.is_dir() {
        return Err("The supplied path is not a directory.".to_string());
    }

    let mut findings = Vec::new();
    let mut project_types = BTreeSet::new();

    let node = exists(&root, "package.json");
    let rust = exists(&root, "Cargo.toml");
    let python = exists(&root, "pyproject.toml")
        || exists(&root, "requirements.txt")
        || exists(&root, "Pipfile");
    let go = exists(&root, "go.mod");
    let java = exists(&root, "pom.xml")
        || exists(&root, "build.gradle")
        || exists(&root, "build.gradle.kts");
    let dotnet = has_dotnet_project(&root);
    let php = exists(&root, "composer.json");
    let ruby = exists(&root, "Gemfile");

    if node {
        project_types.insert("Node.js".to_string());
        check_runtime(&mut findings, "Node.js", "node", "--version");
        check_node_dependency_integrity(&root, &mut findings);
        if !exists(&root, "node_modules") {
            add_finding(
                &mut findings,
                Severity::Info,
                "dependencies",
                "Node.js dependencies directory not found",
                "No node_modules directory exists at the project root.".to_string(),
                "Run the package manager install command if dependencies are required.",
            );
        }
    }

    if rust {
        project_types.insert("Rust".to_string());
        check_runtime(&mut findings, "Rust", "rustc", "--version");
        check_runtime(&mut findings, "Cargo", "cargo", "--version");
        check_lockfile(&root, &mut findings, "Rust", &["Cargo.lock"]);
    }

    if python {
        project_types.insert("Python".to_string());
        let runtime = command_version("python3", "--version")
            .or_else(|| command_version("python", "--version"));

        match runtime {
            Some(version) => add_finding(
                &mut findings,
                Severity::Info,
                "runtime",
                "Python runtime detected",
                version,
                "No action required.",
            ),
            None => add_finding(
                &mut findings,
                Severity::Warning,
                "runtime",
                "Python runtime not detected",
                "Neither python3 nor python could be executed successfully.".to_string(),
                "Install Python and ensure it is available in PATH.",
            ),
        }

        if exists(&root, "pyproject.toml") {
            check_lockfile(
                &root,
                &mut findings,
                "Python",
                &["uv.lock", "poetry.lock", "Pipfile.lock"],
            );
        }
    }

    if go {
        project_types.insert("Go".to_string());
        check_runtime(&mut findings, "Go", "go", "version");
        check_lockfile(&root, &mut findings, "Go", &["go.sum"]);
    }

    if java {
        project_types.insert("Java".to_string());
        check_runtime(&mut findings, "Java", "java", "-version");
    }

    if dotnet {
        project_types.insert(".NET".to_string());
        check_runtime(&mut findings, ".NET", "dotnet", "--version");
    }

    if php {
        project_types.insert("PHP".to_string());
        check_runtime(&mut findings, "PHP", "php", "--version");
        check_lockfile(&root, &mut findings, "PHP", &["composer.lock"]);
    }

    if ruby {
        project_types.insert("Ruby".to_string());
        check_runtime(&mut findings, "Ruby", "ruby", "--version");
        check_lockfile(&root, &mut findings, "Ruby", &["Gemfile.lock"]);
    }

    if project_types.is_empty() {
        add_finding(
            &mut findings,
            Severity::Info,
            "project",
            "No recognized project manifest found",
            "The directory does not contain a supported project manifest at its root.".to_string(),
            "Run the command from a project root containing a supported manifest.",
        );
    } else {
        add_finding(
            &mut findings,
            Severity::Info,
            "project",
            "Project manifests detected",
            project_types.iter().cloned().collect::<Vec<_>>().join(", "),
            "No action required.",
        );
    }

    match run_git(&root, &["rev-parse", "--is-inside-work-tree"]) {
        Some(result) if result == "true" => {
            let changes = run_git(
                &root,
                &[
                    "status",
                    "--porcelain=v1",
                    "--untracked-files=normal",
                    "--ignore-submodules=all",
                ],
            );
            add_git_status_finding(&mut findings, changes);
        }
        _ if root.join(".git").exists() => add_git_status_finding(&mut findings, None),
        _ => add_finding(
            &mut findings,
            Severity::Info,
            "git",
            "Git repository not detected",
            "Could not confirm a working tree. Git may be unavailable.".to_string(),
            "Initialize Git if version control is intended for this project.",
        ),
    }

    findings.extend(extended::run(&root).into_iter().map(|finding| Finding {
        severity: if finding.warning {
            Severity::Warning
        } else {
            Severity::Info
        },
        category: finding.category,
        title: finding.title,
        detail: finding.detail,
        recommendation: finding.recommendation,
    }));

    Ok(DiagnosticReport {
        tool: "devkit".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        project_path: root.display().to_string(),
        project_types: project_types.into_iter().collect(),
        issues: intelligence::build_issues(&findings),
        findings,
        ai_explanation: None,
    })
}

fn print_report(report: &DiagnosticReport) {
    println!("\nDEVKIT DIAGNOSTICS");
    println!("Project: {}", report.project_path);
    println!(
        "Detected: {}",
        if report.project_types.is_empty() {
            "Unknown".to_string()
        } else {
            report.project_types.join(", ")
        }
    );
    println!("\nFINDINGS");

    for finding in &report.findings {
        let severity = match finding.severity {
            Severity::Info => "INFO",
            Severity::Warning => "WARN",
        };

        println!("\n[{severity}] {}", finding.title);
        println!("  {}", finding.detail);
        println!("  Recommendation: {}", finding.recommendation);
    }

    println!("\nGROUPED WARNINGS");
    if report.issues.is_empty() {
        println!("No actionable warnings were grouped into issues.");
    } else {
        for issue in &report.issues {
            println!(
                "\n[{} | score {}] {}",
                issue.priority, issue.priority_score, issue.title
            );
            println!("  {}", issue.summary);
            for action in &issue.actions {
                println!("  Action: {}", action.description);
                if let Some(command) = &action.command {
                    println!("  Suggested command: {command}");
                }
                println!("  Approval required: {}", action.approval_required);
            }
        }
    }

    if let Some(explanation) = &report.ai_explanation {
        println!("\nLOCAL AI EXPLANATION");
        println!("{explanation}");
    }

    println!(
        "\n{} findings and {} actionable issues reported.\n",
        report.findings.len(),
        report.issues.len()
    );
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Baseline { command } => baseline::run(command),
        Commands::Diagnose {
            path,
            json,
            ai,
            model,
        } => match diagnose(&path) {
            Ok(mut report) => {
                let mut ai_failed = false;
                if ai {
                    match intelligence::explain_with_ollama(&report.findings, &model) {
                        Ok(explanation) => report.ai_explanation = Some(explanation),
                        Err(error) => {
                            eprintln!("Local AI explanation unavailable: {error}");
                            ai_failed = true;
                        }
                    }
                }
                if json {
                    match serde_json::to_string_pretty(&report) {
                        Ok(output) => println!("{output}"),
                        Err(error) => {
                            eprintln!("Could not serialize diagnostic report: {error}");
                            std::process::exit(1);
                        }
                    }
                } else {
                    print_report(&report);
                }
                if ai_failed {
                    std::process::exit(1);
                }
            }
            Err(error) => {
                eprintln!("Diagnosis failed: {error}");
                std::process::exit(1);
            }
        },
        Commands::Ports { port, json } => {
            let results = extended::ports(&port);
            if json {
                match serde_json::to_string_pretty(&results) {
                    Ok(output) => println!("{output}"),
                    Err(error) => {
                        eprintln!("Could not serialize port report: {error}");
                        std::process::exit(1);
                    }
                }
            } else {
                println!("DEVKIT PORT DIAGNOSTICS");
                for result in results {
                    let status = if result.available {
                        "AVAILABLE"
                    } else {
                        "IN USE OR UNAVAILABLE"
                    };
                    println!("{}  {}", result.port, status);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static NEXT_ID: AtomicUsize = AtomicUsize::new(0);

    fn test_directory(name: &str) -> PathBuf {
        let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        let path =
            std::env::temp_dir().join(format!("devkit-test-{}-{name}-{id}", std::process::id()));
        fs::create_dir_all(&path).unwrap();
        path
    }

    #[test]
    fn detects_rust_project() {
        let path = test_directory("rust");
        fs::write(
            path.join("Cargo.toml"),
            "[package]\nname = \"sample\"\nversion = \"0.1.0\"\n",
        )
        .unwrap();

        let report = diagnose(&path).unwrap();

        assert!(report.project_types.contains(&"Rust".to_string()));
        assert!(
            report
                .findings
                .iter()
                .any(|finding| finding.title == "Rust lockfile not found")
        );

        fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn detects_node_project_and_lockfile() {
        let path = test_directory("node");
        fs::write(path.join("package.json"), "{\"name\":\"sample\"}").unwrap();
        fs::write(
            path.join("package-lock.json"),
            r#"{"lockfileVersion":3,"packages":{"":{}}}"#,
        )
        .unwrap();

        let report = diagnose(&path).unwrap();

        assert!(report.project_types.contains(&"Node.js".to_string()));
        assert!(
            report
                .findings
                .iter()
                .any(|finding| finding.title == "npm dependencies match the lockfile")
        );

        fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn identifies_unknown_project() {
        let path = test_directory("unknown");

        let report = diagnose(&path).unwrap();

        assert!(report.project_types.is_empty());
        assert!(
            report
                .findings
                .iter()
                .any(|finding| finding.title == "No recognized project manifest found")
        );

        fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn reads_version_from_stderr() {
        let version = first_version_line(b"", br#"openjdk version "21.0.1""#);

        assert_eq!(version.as_deref(), Some("openjdk version \"21.0.1\""));
    }

    #[test]
    fn detects_dotnet_solution_file() {
        let path = test_directory("dotnet");
        fs::write(path.join("Sample.sln"), "").unwrap();

        assert!(has_dotnet_project(&path));

        fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn detects_npm_dependencies_missing_from_lockfile() {
        let path = test_directory("npm-missing");
        fs::write(
            path.join("package.json"),
            r#"{"dependencies":{"react":"^18.0.0","lodash":"^4.0.0"}}"#,
        )
        .unwrap();
        fs::write(
            path.join("package-lock.json"),
            r#"{"lockfileVersion":3,"packages":{"":{"dependencies":{"react":"^18.0.0"}},"node_modules/react":{"version":"18.2.0"}}}"#,
        )
        .unwrap();

        let mut findings = Vec::new();
        check_node_dependency_integrity(&path, &mut findings);

        assert!(findings.iter().any(|finding| {
            finding.title == "Declared dependencies missing from npm lockfile"
                && finding.detail.contains("lodash")
        }));

        fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn detects_matching_npm_dependencies() {
        let path = test_directory("npm-matching");
        fs::write(
            path.join("package.json"),
            r#"{"dependencies":{"react":"^18.0.0"}}"#,
        )
        .unwrap();
        fs::write(
            path.join("package-lock.json"),
            r#"{"lockfileVersion":3,"packages":{"":{"dependencies":{"react":"^18.0.0"}},"node_modules/react":{"version":"18.2.0"}}}"#,
        )
        .unwrap();

        let mut findings = Vec::new();
        check_node_dependency_integrity(&path, &mut findings);

        assert!(
            findings
                .iter()
                .any(|finding| { finding.title == "npm dependencies match the lockfile" })
        );

        fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn detects_npm_dependency_version_mismatch() {
        let path = test_directory("npm-version-mismatch");
        fs::write(
            path.join("package.json"),
            r#"{"dependencies":{"react":"^18.0.0"}}"#,
        )
        .unwrap();
        fs::write(
            path.join("package-lock.json"),
            r#"{"lockfileVersion":3,"packages":{"":{"dependencies":{"react":"^18.0.0"}},"node_modules/react":{"version":"19.0.0"}}}"#,
        )
        .unwrap();

        let mut findings = Vec::new();
        check_node_dependency_integrity(&path, &mut findings);

        assert!(findings.iter().any(|finding| {
            finding.title == "npm dependency version mismatches"
                && finding.detail.contains("react")
                && finding.detail.contains("19.0.0")
        }));

        fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn reports_unsupported_npm_dependency_range() {
        let path = test_directory("npm-unsupported-range");
        fs::write(
            path.join("package.json"),
            r#"{"dependencies":{"react":"18.x"}}"#,
        )
        .unwrap();
        fs::write(
            path.join("package-lock.json"),
            r#"{"lockfileVersion":3,"packages":{"":{"dependencies":{"react":"18.x"}},"node_modules/react":{"version":"18.2.0"}}}"#,
        )
        .unwrap();

        let mut findings = Vec::new();
        check_node_dependency_integrity(&path, &mut findings);

        assert!(findings.iter().any(|finding| {
            finding.title == "Some npm dependency ranges could not be evaluated"
        }));

        assert!(
            !findings
                .iter()
                .any(|finding| { finding.title == "npm dependency version mismatches" })
        );

        fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn rejects_missing_npm_lockfile_version() {
        let path = test_directory("npm-missing-lock-version");
        fs::write(path.join("package.json"), r#"{"dependencies":{}}"#).unwrap();
        fs::write(path.join("package-lock.json"), r#"{"packages":{"":{}}}"#).unwrap();

        let mut findings = Vec::new();
        check_node_dependency_integrity(&path, &mut findings);

        assert!(
            findings
                .iter()
                .any(|finding| { finding.title == "Invalid npm lockfile version" })
        );
        assert!(
            !findings
                .iter()
                .any(|finding| { finding.title == "npm dependencies match the lockfile" })
        );

        fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn rejects_malformed_npm_lockfile_version() {
        let path = test_directory("npm-malformed-lock-version");
        fs::write(path.join("package.json"), r#"{"dependencies":{}}"#).unwrap();
        fs::write(
            path.join("package-lock.json"),
            r#"{"lockfileVersion":"3","packages":{"":{}}}"#,
        )
        .unwrap();

        let mut findings = Vec::new();
        check_node_dependency_integrity(&path, &mut findings);

        assert!(
            findings
                .iter()
                .any(|finding| { finding.title == "Invalid npm lockfile version" })
        );
        assert!(
            !findings
                .iter()
                .any(|finding| { finding.title == "npm dependencies match the lockfile" })
        );

        fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn rejects_unsupported_npm_lockfile_version() {
        let path = test_directory("npm-unsupported-lock-version");
        fs::write(path.join("package.json"), r#"{"dependencies":{}}"#).unwrap();
        fs::write(
            path.join("package-lock.json"),
            r#"{"lockfileVersion":4,"packages":{"":{}}}"#,
        )
        .unwrap();

        let mut findings = Vec::new();
        check_node_dependency_integrity(&path, &mut findings);

        assert!(
            findings
                .iter()
                .any(|finding| { finding.title == "Unsupported npm lockfile version" })
        );
        assert!(
            !findings
                .iter()
                .any(|finding| { finding.title == "npm dependencies match the lockfile" })
        );

        fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn detects_invalid_npm_lockfile() {
        let path = test_directory("npm-invalid");
        fs::write(path.join("package.json"), r#"{"dependencies":{}}"#).unwrap();
        fs::write(path.join("package-lock.json"), "{invalid").unwrap();

        let mut findings = Vec::new();
        check_node_dependency_integrity(&path, &mut findings);

        assert!(
            findings
                .iter()
                .any(|finding| { finding.title == "Invalid package-lock.json" })
        );

        fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn reports_missing_dependency_and_independent_version_mismatch() {
        let path = test_directory("npm-independent-findings");
        fs::write(
            path.join("package.json"),
            r#"{"dependencies":{"react":"^18.0.0","lodash":"^4.0.0"}}"#,
        )
        .unwrap();
        fs::write(
            path.join("package-lock.json"),
            r#"{"lockfileVersion":3,"packages":{"":{"dependencies":{"react":"^18.0.0"}},"node_modules/react":{"version":"19.0.0"}}}"#,
        )
        .unwrap();

        let mut findings = Vec::new();
        check_node_dependency_integrity(&path, &mut findings);

        assert!(findings.iter().any(|finding| {
            finding.title == "Declared dependencies missing from npm lockfile"
                && finding.detail.contains("lodash")
        }));
        assert!(findings.iter().any(|finding| {
            finding.title == "npm dependency version mismatches" && finding.detail.contains("react")
        }));
        assert!(
            !findings
                .iter()
                .any(|finding| finding.title == "npm dependencies match the lockfile")
        );

        fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn incomplete_v3_lockfile_never_reports_success() {
        let path = test_directory("npm-incomplete-lock");
        fs::write(
            path.join("package.json"),
            r#"{"dependencies":{"react":"^18.0.0"}}"#,
        )
        .unwrap();
        fs::write(
            path.join("package-lock.json"),
            r#"{"lockfileVersion":3,"packages":{"node_modules/react":{"version":"18.2.0"}}}"#,
        )
        .unwrap();

        let mut findings = Vec::new();
        check_node_dependency_integrity(&path, &mut findings);

        assert!(
            findings
                .iter()
                .any(|finding| { finding.title == "Incomplete npm lockfile metadata" })
        );
        assert!(
            !findings
                .iter()
                .any(|finding| finding.title == "npm dependencies match the lockfile")
        );

        fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn unresolved_peer_dependency_is_not_reported_as_missing() {
        let path = test_directory("npm-unresolved-peer");
        fs::write(
            path.join("package.json"),
            r#"{"peerDependencies":{"host-package":"^2.0.0"}}"#,
        )
        .unwrap();
        fs::write(
            path.join("package-lock.json"),
            r#"{"lockfileVersion":3,"packages":{"":{"peerDependencies":{"host-package":"^2.0.0"}}}}"#,
        )
        .unwrap();

        let mut findings = Vec::new();
        check_node_dependency_integrity(&path, &mut findings);

        assert!(
            !findings.iter().any(|finding| {
                finding.title == "Declared dependencies missing from npm lockfile"
            })
        );
        assert!(
            findings.iter().any(|finding| {
                finding.title == "Peer dependency versions could not be evaluated"
            })
        );
        assert!(
            !findings
                .iter()
                .any(|finding| { finding.title == "Resolved npm dependency versions unavailable" })
        );

        fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn checks_duplicate_package_declarations_independently() {
        let path = test_directory("npm-duplicate-ranges");
        fs::write(
            path.join("package.json"),
            r#"{"dependencies":{"react":"^18.0.0"},"peerDependencies":{"react":"^19.0.0"}}"#,
        )
        .unwrap();
        fs::write(
            path.join("package-lock.json"),
            r#"{"lockfileVersion":3,"packages":{"":{"dependencies":{"react":"^18.0.0"},"peerDependencies":{"react":"^19.0.0"}},"node_modules/react":{"version":"18.2.0"}}}"#,
        )
        .unwrap();

        let mut findings = Vec::new();
        check_node_dependency_integrity(&path, &mut findings);

        assert!(findings.iter().any(|finding| {
            finding.title == "npm dependency version mismatches"
                && finding.detail.contains("react")
                && finding.detail.contains("^19.0.0")
        }));

        assert!(
            !findings
                .iter()
                .any(|finding| { finding.title == "npm dependencies match the lockfile" })
        );

        fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn failed_git_status_is_not_reported_as_clean() {
        let mut findings = Vec::new();

        add_git_status_finding(&mut findings, None);

        assert!(
            findings
                .iter()
                .any(|finding| { finding.title == "Git working tree status unavailable" })
        );
        assert!(
            !findings
                .iter()
                .any(|finding| { finding.title == "Git working tree clean" })
        );
    }

    #[test]
    fn empty_git_status_reports_clean_working_tree() {
        let mut findings = Vec::new();

        add_git_status_finding(&mut findings, Some(String::new()));

        assert!(
            findings
                .iter()
                .any(|finding| { finding.title == "Git working tree clean" })
        );
    }

    #[test]
    fn rejects_nonexistent_directory() {
        let path = std::env::temp_dir().join(format!("devkit-missing-{}", std::process::id()));

        assert!(diagnose(&path).is_err());
    }
}
