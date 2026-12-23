# SigmaOS-install-info — Current Working & Connection Status

## Component

- **Name:** SigmaOS-install-info
- **Description:** install-info-compatible Info dir manager: START-INFO-DIR-ENTRY/INFO-DIR-SECTION parsing, sorted sectioned dir file, add/remove/test (verified vs texinfo 7.1)
- **Manifest:** `COMPONENT.toml`
- **Agent rules:** `AGENTS.md`

## Working status

- Implementation: Rust crate (`src/lib.rs` + `src/main.rs`), real working code — no stubs.
- Verification gates: `cargo build`, `cargo test`, `cargo clippy -- -D warnings`, `cargo fmt --check`.
- Tests: AAA-pattern integration tests under `tests/`; where the component mirrors a standard Unix tool, output is verified byte-identical against the reference implementation.

## Contract

- Provides:  `install-info`, `sigmaos-install-info`
- Depends on:  
- Interconnect hook: `tools-sigmaos.sh`

## Connection status

- Part of the SigmaOS multi-repository component ecosystem; single `main` branch per repository.
- Cross-component wiring is declared in `COMPONENT.toml` ([contract] provides/depends_on) and exercised through `tools-sigmaos.sh`.
- Gaps and next milestones are tracked in `COMPONENT.toml` ([maturity]) and the project wiki.

## AI agent rules for future development

See `AGENTS.md` — it is the authoritative rule set (build/test gates, no-unsafe, AAA tests,
GPL-3.0-or-later, SigmaOS identity, no upstream references, fail-fast, secure defaults).

### Debian-Track Readiness (Debian/Mint-style stability)

1. **dpkg parity** — `install-info` is part of Debian's `dpkg`
   toolchain; keep dir-file/section semantics identical to Debian
   `install-info` for info-page registration on trixie systems.
2. **Verification** — differential-test against Debian's
   `install-info` on a trixie container.

<!-- sigmaos-whats-next:begin -->

## What's next

- **Declared maturity:** `Stable`
- **Next milestone:** --section override; .gz info files; --output/--quiet flags; dir entry compression
- **Test evidence:** cargo test: 9 unit tests green; add/delete byte-identical vs install-info 7.1; clippy -D warnings clean; fmt clean
- Declared next milestone: --section override; .gz info files; --output/--quiet flags; dir entry compression
- Regression-watch: keep parity audits green, respond to fleet issues, and document behavior changes in `wiki/`.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

<!-- sigmaos-whats-next:end -->
