use crate::{DiagnosticReport, Severity};
use serde::{Deserialize, Serialize};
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

#[derive(clap::Subcommand)]
pub enum Command {
    /// Fail on increased warning counts without modifying the baseline
    Check,
    /// Create or replace the baseline with current warnings
    Update,
}

fn entries(report: &DiagnosticReport) -> Vec<Entry> {
    report
        .findings
        .iter()
        .filter(|f| {
            matches!(f.severity, Severity::Warning)
                && !(f.category == "git" && f.title == "Git working tree has changes")
        })
        .map(|f| {
            let rule = normalize(&f.category);
            let symbol = normalize(&f.title);
            let evidence = normalize(&f.detail);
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
    if !path.try_exists().map_err(|e| e.to_string())? {
        return Err("No baseline found. Run `devkit baseline update` first.".into());
    }
    let text = crate::read_config(path).map_err(|e| e.to_string())?;
    let baseline: Baseline =
        serde_json::from_str(&text).map_err(|e| format!("Invalid baseline: {e}"))?;
    if baseline.version != 1 {
        return Err(format!(
            "Unsupported baseline version: {}",
            baseline.version
        ));
    }
    for entry in &baseline.findings {
        let identity = format!("{}:{}", entry.rule, entry.symbol);
        if entry.id != format!("finding-{}", hash(&identity))
            || entry.fingerprint.len() != 16
            || !entry.fingerprint.bytes().all(|b| b.is_ascii_hexdigit())
        {
            return Err("Invalid baseline ID or fingerprint.".into());
        }
    }
    Ok(baseline)
}

fn save(path: &Path, baseline: &Baseline) -> Result<(), String> {
    let output = serde_json::to_string_pretty(baseline).map_err(|e| e.to_string())?;
    use std::io::Write;
    let temp = path.with_extension(format!("tmp-{}", std::process::id()));
    let mut file = fs::File::create_new(&temp).map_err(|e| e.to_string())?;
    let result = writeln!(file, "{output}").and_then(|_| file.sync_all());
    drop(file);
    result.and_then(|_| fs::rename(&temp, path)).map_err(|e| {
        let _ = fs::remove_file(temp);
        e.to_string()
    })
}

pub fn run(command: Command) {
    let result = execute(command);
    if let Err(error) = result {
        eprintln!("DEVKIT baseline: {error}");
        std::process::exit(2);
    }
}

fn execute(command: Command) -> Result<(), String> {
    let path = Path::new(".devkit-baseline.json");

    let report = super::diagnose(Path::new(".")).map_err(|e| format!("Diagnostics failed: {e}"))?;
    let current = entries(&report);

    match command {
        Command::Update => {
            save(
                path,
                &Baseline {
                    version: 1,
                    findings: current.clone(),
                },
            )?;
            println!("Baseline updated: {} warning findings.", current.len());
        }
        Command::Check => {
            let baseline = load(path)?;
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

            let mut remaining = BTreeMap::new();
            for old in &baseline.findings {
                *remaining
                    .entry((&old.rule, &old.symbol, &old.fingerprint))
                    .or_insert(0usize) += 1;
            }
            for entry in &current {
                let count = remaining
                    .entry((&entry.rule, &entry.symbol, &entry.fingerprint))
                    .or_default();
                if *count == 0 {
                    moved += 1;
                } else {
                    *count -= 1;
                }
            }

            if !regressions.is_empty() {
                for (key, old, new) in regressions {
                    eprintln!("NEW FINDINGS: {} / {}: {} -> {}", key.0, key.1, old, new);
                }
                return Err("Finding count increased. CI check failed.".into());
            }

            println!("Baseline check passed.");
            println!("Current warnings: {}", current.len());
            println!("Moved/refingerprinted findings: {moved}");
        }
    }

    Ok(())
}
