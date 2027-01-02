# SigmaOS-install-info

install-info-compatible Info dir manager: START-INFO-DIR-ENTRY/INFO-DIR-SECTION parsing, sorted sectioned dir file, add/remove/test (verified vs texinfo 7.1)

**Status:** Stable · rust · GPL-3.0-or-later

## Component Contract

- **Provides:** `install-info`, `sigmaos-install-info`
- **Depends on:** none declared
- **Test evidence:** `cargo test: 9 unit tests green; add/delete byte-identical vs install-info 7.1; clippy -D warnings clean; fmt clean`
- **Next milestone:** --section override; .gz info files; --output/--quiet flags; dir entry compression

## Overview

Category: system
Kind: library
Language: Rust

`install-info`-compatible Info `dir` file manager (GNU texinfo).
Parses `START-INFO-DIR-ENTRY`/`END-INFO-DIR-ENTRY` blocks and
`INFO-DIR-SECTION` headers from `.info` files, maintains the `dir`
menu, and renders it canonically:

- fixed boilerplate header for new dir files (`\x1f` separator)
- sections sorted alphabetically; `Miscellaneous` default
- entries sorted by tag within sections
- descriptions aligned at column 32

Verified **byte-identical** against install-info 7.1 for add/delete/
sectioned cases.

## Usage

```sh
install-info [--dir-file=FILE] [--delete|--test] info-file
```

## Library

`parse_info_entries`, `DirFile::{parse,add_info,remove_info,render,
entries_for}`, `Entry::render`, `info_name`, `add`, `remove`, `test`.

## What's next

- Declared next milestone: --section override; .gz info files; --output/--quiet flags; dir entry compression
- Regression-watch: keep parity audits green, respond to fleet issues, and document behavior changes in `wiki/`.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- SigmaOS-shared-mime-info — freedesktop MIME database compiler
- SigmaOS-dpkg-scanpackages — Packages index sibling tooling

## Links

- [Repository](https://github.com/AaryanSinghChauhan09/SigmaOS-install-info)
- [README](../README.md) · [AGENTS](../AGENTS.md) · [COMPONENT.toml](../COMPONENT.toml)
- [SigmaOS Fleet Registry](https://github.com/AaryanSinghChauhan09/SigmaOS)
- [SigmaOS Documentation](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki)
