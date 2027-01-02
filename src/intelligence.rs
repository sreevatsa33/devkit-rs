use crate::Finding;
use serde::Serialize;
use std::collections::BTreeMap;
use std::io::Write;
use std::process::{Command, Stdio};

#[derive(Serialize)]
pub struct DiagnosticIssue {
    pub id: String,
    pub category: String,
    pub title: String,
    pub priority: String,
    pub priority_score: u8,
    pub summary: String,
    pub related_findings: Vec<String>,
    pub actions: Vec<ActionStep>,
}

#[derive(Serialize)]
pub struct ActionStep {
    pub description: String,
    pub command: Option<String>,
    pub approval_required: bool,
}

fn category_score(category: &str) -> u8 {
    match category {
        "security" => 90,
        "dependencies" => 76,
        "runtime" => 72,
        "configuration" => 66,
        "build" => 62,
        "services" => 48,
        "git" => 38,
        _ => 50,
    }
}

fn priority(score: u8) -> &'static str {
    match score {
        85..=100 => "CRITICAL",
        70..=84 => "HIGH",
        45..=69 => "MEDIUM",
        _ => "LOW",
    }
}

fn suggested_command(finding: &Finding) -> Option<String> {
    let title = finding.title.to_ascii_lowercase();

    if title.contains("missing locally") || title.contains("missing from npm lockfile") {
        Some("npm install".to_string())
    } else if title.contains("node.js does not satisfy") {
        Some("node --version".to_string())
    } else if title.contains("typescript configuration") && title.contains("could not be parsed") {
        None
    } else if title.contains("working tree has changes") {
        Some("git status --short".to_string())
    } else if title.contains("environment files are tracked") {
        Some(format!(
            "git ls-files -- {}",
            crate::extended::ENV_FILES.join(" ")
        ))
    } else if title.contains("lockfile not found") && finding.category == "dependencies" {
        None
    } else if title.contains("docker is unavailable") {
        Some("docker --version".to_string())
    } else {
        None
    }
}

pub fn build_issues(findings: &[Finding]) -> Vec<DiagnosticIssue> {
    let mut groups: BTreeMap<String, Vec<&Finding>> = BTreeMap::new();

    for finding in findings {
        if matches!(finding.severity, crate::Severity::Warning) {
            groups
                .entry(finding.category.clone())
                .or_default()
                .push(finding);
        }
    }

    let mut issues: Vec<DiagnosticIssue> = groups
        .into_iter()
        .map(|(category, group)| {
            let score = category_score(&category)
                .saturating_add(((group.len().saturating_sub(1) * 3).min(10)) as u8)
                .min(100);

            let related_findings = group
                .iter()
                .map(|finding| finding.title.clone())
                .collect::<Vec<_>>();

            let actions = group
                .iter()
                .map(|finding| ActionStep {
                    description: finding.recommendation.clone(),
                    command: suggested_command(finding),
                    approval_required: true,
                })
                .collect::<Vec<_>>();

            let title = match category.as_str() {
                "security" => "Project security needs attention",
                "dependencies" => "Dependency integrity needs attention",
                "runtime" => "Runtime compatibility needs attention",
                "configuration" => "Project configuration needs attention",
                "build" => "Build environment needs attention",
                "services" => "Local services need investigation",
                "git" => "Version-control state needs attention",
                _ => "Project issues need investigation",
            };

            DiagnosticIssue {
                id: format!("issue-{}", category.replace(' ', "-")),
                category,
                title: title.to_string(),
                priority: priority(score).to_string(),
                priority_score: score,
                summary: format!(
                    "{} related warning(s) were grouped into this issue.",
                    group.len()
                ),
                related_findings,
                actions,
            }
        })
        .collect();

    issues.sort_by(|a, b| {
        b.priority_score
            .cmp(&a.priority_score)
            .then_with(|| a.category.cmp(&b.category))
    });

    issues
}

fn dependency_explanation(warnings: &[&Finding]) -> Option<String> {
    let mismatch = warnings.iter().any(|finding| {
        finding.category == "dependencies"
            && matches!(
                finding.title.as_str(),
                crate::MISSING_FROM_LOCKFILE | crate::UNDECLARED_IN_MANIFEST
            )
    });
    if !mismatch {
        return None;
    }

    // Keep both directions intact, even when the same report has other warnings.
    let lines = warnings
        .iter()
        .map(|finding| format!("- {} {}", finding.detail, finding.recommendation))
        .collect::<Vec<_>>();
    Some(lines.join("\n"))
}

fn clean_ollama_output(bytes: &[u8]) -> String {
    let mut text =
        strip_ansi_escapes::strip_str(String::from_utf8_lossy(bytes).replace('\t', "    "));
    text.retain(|c| !c.is_control() || matches!(c, '\n' | '\t'));
    text.trim().to_owned()
}

pub fn explain_with_ollama(findings: &[Finding], model: &str) -> Result<String, String> {
    if model.trim().is_empty() {
        return Err("Model name cannot be empty.".to_string());
    }

    let relevant: Vec<&Finding> = findings
        .iter()
        .filter(|finding| matches!(finding.severity, crate::Severity::Warning))
        .collect();

    if relevant.is_empty() {
        return Ok("No warning findings require explanation.".to_string());
    }

    if let Some(explanation) = dependency_explanation(&relevant) {
        return Ok(explanation);
    }

    // ollama run can pull absent models automatically.
    let models = Command::new("ollama")
        .arg("list")
        .output()
        .map_err(|e| format!("Could not start Ollama: {e}. Check PATH."))?;
    if !models.status.success() {
        return Err(format!(
            "Could not list Ollama models: {}",
            clean_ollama_output(&models.stderr)
        ));
    }
    let latest = format!("{model}:latest");
    if model.starts_with('-')
        || !String::from_utf8_lossy(&models.stdout)
            .lines()
            .skip(1)
            .filter_map(|line| line.split_whitespace().next())
            .any(|name| name == model || name == latest)
    {
        return Err("Model not installed. Choose a model from ollama list.".into());
    }

    let report = serde_json::to_string(&relevant)
        .map_err(|error| format!("Could not prepare diagnostic context: {error}"))?;

    let prompt = format!(
        "You are a software troubleshooting assistant. Analyze these local project diagnostic findings. Identify likely root causes, explain relationships between findings, and give a short ordered troubleshooting plan. Distinguish confirmed facts from hypotheses. Never claim to have inspected files that are not represented in the findings. Do not recommend destructive commands without explaining their consequences. Diagnostic findings JSON: {report}"
    );

    let mut child = Command::new("ollama")
        .args(["run", model])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| {
            format!("Could not start Ollama: {error}. Install Ollama and ensure it is in PATH.")
        })?;

    child
        .stdin
        .take()
        .ok_or_else(|| "Could not open Ollama stdin.".to_string())?
        .write_all(prompt.as_bytes())
        .map_err(|error| format!("Could not send diagnostic context to Ollama: {error}"))?;

    let output = child
        .wait_with_output()
        .map_err(|error| format!("Ollama process failed: {error}"))?;

    if !output.status.success() {
        return Err(clean_ollama_output(&output.stderr));
    }

    let explanation = clean_ollama_output(&output.stdout);

    if explanation.is_empty() {
        return Err("Ollama returned an empty explanation.".to_string());
    }

    Ok(explanation)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cleans_cursor_movements_and_preserves_readable_text() {
        assert_eq!(
            clean_ollama_output("he\x1b[3D\x1b[Kllo\r\n\t世界\x1b[0m".as_bytes()),
            "hello\n    世界"
        );
        assert!(clean_ollama_output(b"\x1b[2D\x1b[K").is_empty());
    }

    fn warning(category: &str, title: &str) -> Finding {
        Finding {
            severity: crate::Severity::Warning,
            category: category.to_string(),
            title: title.to_string(),
            detail: "test detail".to_string(),
            recommendation: "Review the issue.".to_string(),
        }
    }

    #[test]
    fn dependency_explanation_preserves_unrelated_warnings() {
        let mismatch = warning("dependencies", crate::MISSING_FROM_LOCKFILE);
        let runtime = Finding {
            detail: "Neither python3 nor python could be executed successfully.".into(),
            recommendation: "Install Python and ensure it is available in PATH.".into(),
            ..warning("runtime", "Python runtime not detected")
        };

        let explanation = dependency_explanation(&[&mismatch, &runtime]).unwrap();
        assert!(explanation.contains(&runtime.detail));
        assert!(explanation.contains(&runtime.recommendation));
    }

    #[test]
    fn unrelated_dependency_warnings_do_not_trigger_the_fallback() {
        let other = warning("dependencies", "Declared npm packages are missing locally");
        assert!(dependency_explanation(&[&other]).is_none());
    }

    #[test]
    fn groups_findings_by_category() {
        let findings = vec![
            warning("dependencies", "Missing package A"),
            warning("dependencies", "Missing package B"),
            warning("runtime", "Runtime unavailable"),
        ];

        let issues = build_issues(&findings);

        assert_eq!(issues.len(), 2);
        assert_eq!(issues[0].category, "dependencies");
        assert_eq!(issues[0].related_findings.len(), 2);
    }

    #[test]
    fn prioritises_security_issues() {
        let findings = vec![
            warning("git", "Uncommitted changes"),
            warning("security", "Environment files are tracked by Git"),
        ];

        let issues = build_issues(&findings);

        assert_eq!(issues[0].category, "security");
        assert_eq!(issues[0].priority, "CRITICAL");
    }

    #[test]
    fn excludes_informational_findings() {
        let findings = vec![Finding {
            severity: crate::Severity::Info,
            category: "runtime".to_string(),
            title: "Runtime detected".to_string(),
            detail: "test".to_string(),
            recommendation: "No action required.".to_string(),
        }];

        assert!(build_issues(&findings).is_empty());
    }

    #[test]
    fn remediation_never_executes_commands() {
        let findings = vec![warning(
            "dependencies",
            "Declared npm packages are missing locally",
        )];
        let issues = build_issues(&findings);

        assert_eq!(issues[0].actions[0].command.as_deref(), Some("npm install"));
        assert!(issues[0].actions[0].approval_required);
    }
}
