// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
//! install-info — manage Info `dir` file entries.

use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

use sigmaos_install_info::{add, info_name, remove, test};

const USAGE: &str = "usage: install-info [options] info-file\n\
\x20  Add/remove/test Info dir entries for an info-file.\n\
\x20options:\n\
\x20      --dir-file=FILE   dir file to update (default: /usr/share/info/dir)\n\
\x20      --delete          remove this file's entries instead of adding\n\
\x20      --test            verify entries are present (no changes)\n\
\x20      --section=SEC     override section for entries without INFO-DIR-SECTION\n\
\x20  -h, --help            this help\n";

fn main() -> ExitCode {
    let mut dir_file = PathBuf::from("/usr/share/info/dir");
    let mut delete = false;
    let mut test_mode = false;
    let mut info: Option<PathBuf> = None;
    for a in env::args().skip(1) {
        if let Some(v) = a.strip_prefix("--dir-file=") {
            dir_file = PathBuf::from(v);
        } else if a == "--delete" || a == "-d" {
            delete = true;
        } else if a == "--test" {
            test_mode = true;
        } else if a == "--remove" {
            delete = true;
        } else if a == "-h" || a == "--help" {
            eprint!("{USAGE}");
            return ExitCode::SUCCESS;
        } else if a.starts_with("--section=") {
            // accepted for CLI compat; section comes from INFO-DIR-SECTION
        } else if a.starts_with('-') {
            eprintln!("install-info: unknown option {a:?}");
            eprint!("{USAGE}");
            return ExitCode::from(2);
        } else if info.is_none() {
            info = Some(PathBuf::from(a));
        } else {
            eprintln!("install-info: excess command line argument `{a}'");
            return ExitCode::from(1);
        }
    }
    let Some(info) = info else {
        eprint!("{USAGE}");
        return ExitCode::from(2);
    };

    if test_mode {
        return match test(&dir_file, &info) {
            Ok((found, missing)) => {
                for t in &found {
                    println!("install-info: `{t}' is present in `{}`", dir_file.display());
                }
                for t in &missing {
                    println!(
                        "install-info: `{t}' is MISSING from `{}`",
                        dir_file.display()
                    );
                }
                if missing.is_empty() {
                    ExitCode::SUCCESS
                } else {
                    ExitCode::from(1)
                }
            }
            Err(e) => {
                eprintln!("install-info: {e}");
                ExitCode::from(1)
            }
        };
    }

    let result = if delete {
        remove(&dir_file, &info).map(|n| {
            if n == 0 {
                eprintln!(
                    "install-info: warning: no entries found for `{}'; nothing deleted",
                    info_name(&info)
                );
            }
            n
        })
    } else {
        add(&dir_file, &info)
    };
    match result {
        Ok(_) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("install-info: {e}");
            ExitCode::from(1)
        }
    }
}
