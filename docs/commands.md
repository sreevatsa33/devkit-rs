# Command reference

These commands describe the 0.1.0 source tree. Use `devkit --version` and
`devkit <command> --help` to check an installed build.

## Project diagnostics

```bash
devkit diagnose
devkit diagnose -p ./my-project --json
devkit diagnose --path . --ai --model qwen2.5:3b
```

`-p` or `--path` defaults to the current directory. DevKit checks the
directory itself, without recursively discovering projects. Runtime checks
use tools on the caller's PATH. Git status covers the enclosing working
tree including untracked entries, excluding submodule changes. The ignore
check only looks for a root .gitignore beside .git.

JSON contains tool, version, project_path, project_types, findings, issues
and an optional ai_explanation. Findings include severity (info or warning),
category, title, detail and recommendation. Issue IDs identify categories.
Review suggested commands before running them. DevKit never runs those commands.

`--ai` uses the configured Ollama CLI. Check `ollama list` and choose an
installed model with `--model` (default `qwen2.5:3b`). With no warnings,
DevKit returns a short message. Missing or extra npm root declarations
trigger built-in guidance for all warnings. Otherwise warning JSON is sent
via stdin to `ollama run` after checking the model list. Check your endpoint
and model before using private project information. AI output can be wrong.

## Port diagnostics

```bash
devkit ports
devkit ports -p 3000 --port 5173 --json
```

Each distinct port (1–65535) is tested once in request order. Defaults are
3000, 3001, 4000, 5000, 5173, 8000, 8080, 8081 and 9000. JSON is an array
of objects with numeric port and boolean available. DevKit tries an IPv4 loopback connection before binding. A reachable listener counts as unavailable. A successful temporary
IPv4 loopback bind provides no reservation. Permission errors can also
make a port unavailable. IPv6-only listeners can coexist with an IPv4 bind.

Separately, `diagnose` connects to 127.0.0.1 and ::1 on 3000, 3001, 4000,
5000, 5173, 8000, 8080, 5432, 6379 and 27017. This can appear in service logs.
Process hints depend on lsof and ps and may match another interface.
Service identity and application health are unknown.

## Baselines

Run in the project root, with the same tools and installed dependencies in CI.

```bash
devkit baseline update
git diff -- .devkit-baseline.json
git add .devkit-baseline.json
# After reviewing and committing the baseline, run in CI
devkit baseline check
```

Update creates or replaces the file, including when a prior baseline is
invalid. Review new files directly. Check never refreshes the file.
A higher warning count in any normalized category/title pair fails even
if another category improved. Fewer warnings pass. Changed details at the
same count are reported as moved/refingerprinted and pass. There is no
source-location tracking. One warning can summarize many packages, so a
new package in an existing warning can pass. Run update after reviewing
improvements to lower the permitted counts.

Info findings and ordinary working-tree changes are excluded. A failed
Git status check in a detected repository still counts. Baselines depend
on the runtime environment and rule wording. Review updates on upgrades.

## Exit status

- 0 means diagnostics completed (warnings or unavailable ports are allowed),
  or a baseline operation succeeded.
- 1 means a diagnostic or output error. If Ollama fails, the deterministic
  report is still printed and the error goes to stderr.
- 2 means invalid CLI usage, a baseline regression or a baseline operation
  error, including missing, invalid or unsupported baselines.

A missing project directory fails before producing JSON. Check the exit
status before parsing stdout.
