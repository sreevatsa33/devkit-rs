use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

#[derive(Serialize, Deserialize, Clone, Debug)]
struct Entry {
    id: String,
    rule: String,
    symbol: String,
    fingerprint: String,
}

#[derive(Serialize, Deserialize, Default)]
struct Baseline {
    version: u32,
    findings: Vec<Entry>,
}

fn normalize(value: &str) -> String {
    value.split_whitespace().collect::<String>().to_lowercase()
}

fn hash(value: &str) -> String {
    let mut hash: u64 = 0xcbf29ce484222325;
    for byte in value.bytes() {
        hash ^= byte as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    format!("{hash:016x}")
}

fn entries(report: &Value) -> Vec<Entry> {
    report["findings"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|f| f["severity"] == "warning")
        .map(|f| {
            let rule = normalize(f["category"].as_str().unwrap_or("unknown"));
            let symbol = normalize(f["title"].as_str().unwrap_or("unknown"));
            let evidence = normalize(f["detail"].as_str().unwrap_or(""));
            let identity = format!("{rule}:{symbol}");
            Entry {
                id: format!("finding-{}", hash(&identity)),
                rule,
                symbol,
                fingerprint: hash(&evidence),
            }
        })
        .collect()
}

fn load(path: &Path) -> Result<Baseline, String> {
    if !path.exists() {
        return Ok(Baseline {
            version: 1,
            findings: Vec::new(),
        });
    }
    let text = fs::read_to_string(path).map_err(|e| e.to_string())?;
    serde_json::from_str(&text).map_err(|e| format!("Invalid baseline: {e}"))
}

fn save(path: &Path, baseline: &Baseline) -> Result<(), String> {
    let output = serde_json::to_string_pretty(baseline).map_err(|e| e.to_string())?;
    fs::write(path, format!("{output}\n")).map_err(|e| e.to_string())
}

pub fn run(args: &[String]) {
    let result = execute(args);
    if let Err(error) = result {
        eprintln!("DEVKIT baseline: {error}");
        std::process::exit(2);
    }
}

fn execute(args: &[String]) -> Result<(), String> {
    let command = args.first().map(String::as_str).unwrap_or("");
    let path = Path::new(".devkit-baseline.json");

    let report = super::diagnose(Path::new(".")).map_err(|e| format!("Diagnostics failed: {e}"))?;
    let report = serde_json::to_value(report).map_err(|e| e.to_string())?;
    let current = entries(&report);

    match command {
        "update" => {
            save(
                path,
                &Baseline {
                    version: 1,
                    findings: current.clone(),
                },
            )?;
            println!("Baseline updated: {} warning findings.", current.len());
        }
        "check" => {
            let mut baseline = load(path)?;
            if !path.exists() {
                return Err("No baseline found. Run `devkit baseline update` first.".into());
            }
            if baseline.version != 1 {
                return Err(format!(
                    "Unsupported baseline version: {}",
                    baseline.version
                ));
            }

            let mut old_counts = BTreeMap::new();
            let mut new_counts = BTreeMap::new();

            for entry in &baseline.findings {
                *old_counts
                    .entry((entry.rule.clone(), entry.symbol.clone()))
                    .or_insert(0usize) += 1;
            }
            for entry in &current {
                *new_counts
                    .entry((entry.rule.clone(), entry.symbol.clone()))
                    .or_insert(0usize) += 1;
            }

            let mut regressions = Vec::new();
            let mut moved = 0usize;

            for (key, count) in &new_counts {
                let old = old_counts.get(key).copied().unwrap_or(0);
                if count > &old {
                    regressions.push((key.clone(), old, *count));
                }
            }

            for entry in &current {
                if baseline.findings.iter().any(|old| {
                    old.rule == entry.rule
                        && old.symbol == entry.symbol
                        && old.fingerprint != entry.fingerprint
                }) {
                    moved += 1;
                }
            }

            if !regressions.is_empty() {
                for (key, old, new) in regressions {
                    eprintln!("NEW FINDINGS: {} / {}: {} -> {}", key.0, key.1, old, new);
                }
                return Err("Finding count increased. CI check failed.".into());
            }

            baseline.findings = current.clone();
            save(path, &baseline)?;

            println!("Baseline check passed.");
            println!("Current warnings: {}", current.len());
            println!("Moved/refingerprinted findings: {moved}");
            println!("Baseline refreshed.");
        }
        _ => return Err("Usage: devkit baseline <update|check>".into()),
    }

    Ok(())
}
