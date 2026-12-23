# AGENTS.md — SigmaOS-install-info

## Build & Test

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

## Rules

- No unsafe code (`#![forbid(unsafe_code)]`).
- No hardcoded secrets — env vars or secret manager only.
- GPL-3.0-or-later. SigmaOS identity only; no upstream project references.
- Single `main` branch; tests follow AAA pattern.
- Component manifest: `COMPONENT.toml`. Interconnect: `tools-sigmaos.sh`.
- NO DEMO & NO STUB — real working code only.

## Component notes

- Verified byte-identical vs GNU install-info 7.1 (add, delete,
  multi-section cases).
- `DIR_HEADER` is verbatim upstream boilerplate incl. `\x1f` line;
  written via `\x20` escapes because `\`-continuations strip indent.
- Entries keep declared `(file)` refs; delete/test match on
  basename-minus-.info[.gz].
- One info file per invocation (upstream rejects extra args).

## Repository Skill

- Read `.agents/skills/sigmaos-install-info-maintenance/SKILL.md` before changing code, tests, manifests, or documentation.
- Also load `~/.agents/skills/sigmaos-universal-component-maintenance/SKILL.md` (universal rules for all SigmaOS repos).
- Also load `~/.agents/skills/sigmaos-engineering-principles-extended/SKILL.md` (domain-specific rules).
- Also load `.agents/skills/sigmaos-debian-mint-parity/SKILL.md`, `.agents/skills/sigmaos-testing-and-verification/SKILL.md`, and `.agents/skills/sigmaos-docs-wiki-and-security/SKILL.md`.
