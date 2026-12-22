# SigmaOS-install-info Component Wiki

install-info-compatible Info dir manager: START-INFO-DIR-ENTRY/INFO-DIR-SECTION parsing, sorted sectioned dir file, add/remove/test (verified vs texinfo 7.1)

## Overview

SigmaOS-install-info is a SigmaOS component. **Kind:** library · **Category:** system

**Provides:** `install-info`, `sigmaos-install-info`

**Depends on:** (none)

**License:** GPL-3.0-or-later · **Maturity:** stable

**Test evidence:** cargo test: 9 unit tests green; add/delete byte-identical vs install-info 7.1; clippy -D warnings clean; fmt clean

## Engineering principles

SigmaOS components follow fleet-wide rules: single responsibility,
fail-fast errors, secure defaults, SOLID/GRASP, DRY/KISS/YAGNI,
AAA + FIRST testing, SigmaOS identity only, GPL-3.0-or-later, and
`#![forbid(unsafe_code)]` outside kernel/driver modules.

## Development & verification

Run the build/test/lint gates before committing:

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

See `AGENTS.md` and `COMPONENT.toml` for the full contract and agent rules.

## Roadmap

**Next milestone:** --section override; .gz info files; --output/--quiet flags; dir entry compression

## See Also

- [Home](Home.md)
- [SigmaOS connector](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet registry and hub

---

*This page summarizes registry metadata; implementation details are established from the component repository's source, CI, and release evidence.*
