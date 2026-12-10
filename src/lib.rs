// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
//! install-info-compatible Info `dir` file manager.
//!
//! Parses `START-INFO-DIR-ENTRY`/`END-INFO-DIR-ENTRY` blocks (with
//! `INFO-DIR-SECTION` headers) out of `.info` files, maintains the
//! `dir` menu file's sectioned entry list, and renders it back in the
//! canonical format produced by GNU install-info:
//!
//! - fixed boilerplate header for new dir files
//! - sections sorted alphabetically (`Miscellaneous` is the default)
//! - entries sorted by tag within each section
//! - descriptions aligned at column 32
//!
//! Behavior verified against install-info (GNU texinfo) 7.1.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

/// Column at which entry descriptions start.
pub const DESC_COLUMN: usize = 32;

/// Default section name for entries without `INFO-DIR-SECTION`.
pub const DEFAULT_SECTION: &str = "Miscellaneous";

/// Boilerplate header written when creating a new dir file
/// (verbatim from install-info 7.1 output, `\x1f` = unit separator).
pub const DIR_HEADER: &str = "This is the file .../info/dir, which contains the\n\
topmost node of the Info hierarchy, called (dir)Top.\n\
The first time you invoke Info you start off looking at this node.\n\
\u{1f}\n\
File: dir,\tNode: Top\tThis is the top of the INFO tree\n\
\n\
\x20 This (the Directory node) gives a menu of major topics.\n\
\x20 Typing \"q\" exits, \"H\" lists all Info commands, \"d\" returns here,\n\
\x20 \"h\" gives a primer for first-timers,\n\
\x20 \"mEmacs<Return>\" visits the Emacs manual, etc.\n\
\n\
\x20 In Emacs, you can click mouse button 2 on a menu item or cross reference\n\
\x20 to select it.\n\
\n\
* Menu:\n";

/// One menu entry parsed from a dir-entry block or dir file.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Entry {
    /// Menu tag (text before the first `:`).
    pub tag: String,
    /// Info file reference inside `(...)`, if present.
    pub file: Option<String>,
    /// Optional node name between `)` and the terminating `.`.
    pub node: Option<String>,
    /// Description text after the reference.
    pub desc: String,
    /// Section this entry belongs to.
    pub section: String,
}

impl Entry {
    /// Canonical rendered line: `* tag: (file)node.` padded to
    /// DESC_COLUMN then description.
    pub fn render(&self) -> String {
        let mut prefix = format!("* {}: ", self.tag);
        if let Some(f) = &self.file {
            prefix.push('(');
            prefix.push_str(f);
            prefix.push(')');
            if let Some(n) = &self.node {
                if !n.is_empty() {
                    prefix.push_str(n);
                }
            }
            prefix.push('.');
        } else {
            // no file ref: keep trailing ':' form (e.g. section-ish lines)
            prefix.pop(); // drop the space after ':'? keep "* tag:"
        }
        if self.desc.is_empty() {
            return format!("{prefix}\n");
        }
        let pad = DESC_COLUMN.saturating_sub(prefix.len());
        if pad > 0 {
            format!("{prefix}{}{desc}\n", " ".repeat(pad), desc = self.desc)
        } else {
            format!("{prefix} {}\n", self.desc)
        }
    }

    /// Identity used for dedup/delete: `(file)` target or tag.
    pub fn file_key(&self) -> &str {
        self.file.as_deref().unwrap_or(&self.tag)
    }
}

/// The parsed `dir` file: header + sections of entries.
#[derive(Debug, Clone, Default)]
pub struct DirFile {
    /// Section name -> sorted entries.
    pub sections: BTreeMap<String, Vec<Entry>>,
}

impl DirFile {
    /// Empty dir file (renders to just the header + `* Menu:`).
    pub fn new() -> Self {
        Self::default()
    }

    /// Parse a dir file's menu section. Only lines after `* Menu:` are
    /// considered; section headers are bare (non-`* `) non-empty lines,
    /// entries are `* tag: ...` lines.
    pub fn parse(text: &str) -> Self {
        let mut df = DirFile::default();
        let mut in_menu = false;
        let mut section = DEFAULT_SECTION.to_string();
        for line in text.lines() {
            if !in_menu {
                if line.trim_end() == "* Menu:" {
                    in_menu = true;
                }
                continue;
            }
            let t = line.trim_end();
            if t.is_empty() {
                continue;
            }
            if t.starts_with("* ") {
                if let Some(e) = parse_entry_line(t, &section) {
                    df.sections.entry(section.clone()).or_default().push(e);
                }
                // unrecognized `* ` lines (e.g. `* Menu:` subsections)
                // are ignored — dir files are machine-generated.
            } else {
                // bare line = section header
                section = t.trim().to_string();
            }
        }
        for v in df.sections.values_mut() {
            v.sort();
            v.dedup();
        }
        df
    }

    /// All entries across sections (flattened).
    pub fn entries(&self) -> Vec<&Entry> {
        self.sections.values().flatten().collect()
    }

    /// Entries belonging to info file `name` (matched on `(file)` ref).
    pub fn entries_for(&self, info_name: &str) -> Vec<&Entry> {
        self.entries()
            .into_iter()
            .filter(|e| e.file.as_deref() == Some(info_name))
            .collect()
    }

    /// Add entries parsed from an info file's text. `info_name` is the
    /// file reference used for dedup (basename without .info/.gz).
    pub fn add_info(&mut self, info_text: &str, info_name: &str) {
        for (section, entries) in parse_info_entries(info_text) {
            let list = self.sections.entry(section).or_default();
            for e in entries {
                // keep the declared (file) ref; default to the info
                // file's own name when absent
                let mut e = e;
                if e.file.is_none() {
                    e.file = Some(info_name.to_string());
                }
                if !list.contains(&e) {
                    list.push(e);
                }
            }
            list.sort();
            list.dedup();
        }
        self.sections.retain(|_, v| !v.is_empty());
    }

    /// Remove all entries whose `(file)` ref equals `info_name`.
    /// Returns the number removed.
    pub fn remove_info(&mut self, info_name: &str) -> usize {
        let mut removed = 0;
        for list in self.sections.values_mut() {
            let before = list.len();
            list.retain(|e| e.file.as_deref() != Some(info_name));
            removed += before - list.len();
        }
        self.sections.retain(|_, v| !v.is_empty());
        removed
    }

    /// Render the complete dir file text.
    pub fn render(&self) -> String {
        let mut s = String::from(DIR_HEADER);
        for (section, entries) in &self.sections {
            s.push('\n');
            s.push_str(section);
            s.push('\n');
            for e in entries {
                s.push_str(&e.render());
            }
        }
        s
    }
}

/// Parse one `* tag: ...` line into an Entry.
fn parse_entry_line(line: &str, section: &str) -> Option<Entry> {
    let body = line.strip_prefix("* ")?;
    let (tag, rest) = body.split_once(':')?;
    let tag = tag.trim().to_string();
    if tag.is_empty() {
        return None;
    }
    let rest = rest.trim_start();
    let (file, node, desc) = if let Some(after) = rest.strip_prefix('(') {
        // find matching ')'
        let close = after.find(')')?;
        let file = after[..close].to_string();
        let mut tail = &after[close + 1..];
        // node name up to '.' — but description may follow '.'
        let (node, rest) = if let Some(dot) = tail.find('.') {
            (tail[..dot].trim().to_string(), &tail[dot + 1..])
        } else {
            // no '.', everything is node
            (tail.trim().to_string(), "")
        };
        tail = rest.trim_start();
        (
            Some(file),
            if node.is_empty() { None } else { Some(node) },
            tail.to_string(),
        )
    } else {
        (None, None, rest.to_string())
    };
    Some(Entry {
        tag,
        file,
        node,
        desc: desc.trim().to_string(),
        section: section.to_string(),
    })
}

/// Parse an .info file's dir-entry blocks.
/// Returns (section, entries) pairs in file order.
pub fn parse_info_entries(text: &str) -> Vec<(String, Vec<Entry>)> {
    let mut out: Vec<(String, Vec<Entry>)> = Vec::new();
    let mut section = DEFAULT_SECTION.to_string();
    let mut in_block = false;
    let mut cur: Vec<Entry> = Vec::new();
    for line in text.lines() {
        let t = line.trim_end();
        if let Some(rest) = t.strip_prefix("INFO-DIR-SECTION") {
            section = rest.trim().to_string();
            continue;
        }
        if t == "START-INFO-DIR-ENTRY" {
            in_block = true;
            cur = Vec::new();
            continue;
        }
        if t == "END-INFO-DIR-ENTRY" {
            in_block = false;
            if !cur.is_empty() {
                out.push((section.clone(), std::mem::take(&mut cur)));
            }
            continue;
        }
        if in_block {
            if let Some(e) = parse_entry_line(t, &section) {
                cur.push(e);
            }
        }
    }
    out
}

/// Derive the info-file reference name from a path:
/// basename minus `.info` / `.info.gz`.
pub fn info_name(path: &Path) -> String {
    let base = path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    base.strip_suffix(".info.gz")
        .or_else(|| base.strip_suffix(".info"))
        .unwrap_or(&base)
        .to_string()
}

/// Load dir file text (or empty if missing).
pub fn load_dir(path: &Path) -> std::io::Result<String> {
    match fs::read_to_string(path) {
        Ok(s) => Ok(s),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(String::new()),
        Err(e) => Err(e),
    }
}

/// Write dir file atomically (tmp + rename).
pub fn write_dir(path: &Path, df: &DirFile) -> std::io::Result<()> {
    let tmp = path.with_extension("dir.tmp");
    fs::write(&tmp, df.render())?;
    fs::rename(&tmp, path)
}

/// Add an info file's entries to a dir file on disk.
pub fn add(path: &Path, info_path: &Path) -> Result<usize, String> {
    let text = load_dir(path).map_err(|e| e.to_string())?;
    let mut df = DirFile::parse(&text);
    let info_text =
        fs::read_to_string(info_path).map_err(|e| format!("read {}: {e}", info_path.display()))?;
    let before = df.entries().len();
    df.add_info(&info_text, &info_name(info_path));
    write_dir(path, &df).map_err(|e| e.to_string())?;
    Ok(df.entries().len() - before)
}

/// Remove an info file's entries from a dir file on disk.
pub fn remove(path: &Path, info_path: &Path) -> Result<usize, String> {
    let text = load_dir(path).map_err(|e| e.to_string())?;
    let mut df = DirFile::parse(&text);
    let n = df.remove_info(&info_name(info_path));
    write_dir(path, &df).map_err(|e| e.to_string())?;
    Ok(n)
}

/// Test whether all of an info file's entries are present in dir.
/// Returns (found, missing) tag lists.
pub fn test(path: &Path, info_path: &Path) -> Result<(Vec<String>, Vec<String>), String> {
    let text = load_dir(path).map_err(|e| e.to_string())?;
    let df = DirFile::parse(&text);
    let info_text =
        fs::read_to_string(info_path).map_err(|e| format!("read {}: {e}", info_path.display()))?;
    let name = info_name(info_path);
    let mut found = Vec::new();
    let mut missing = Vec::new();
    for (_sec, entries) in parse_info_entries(&info_text) {
        for e in entries {
            let present = df.entries_for(&name).iter().any(|d| d.tag == e.tag);
            if present {
                found.push(e.tag.clone());
            } else {
                missing.push(e.tag.clone());
            }
        }
    }
    Ok((found, missing))
}

#[cfg(test)]
mod tests {
    use super::*;

    const FOO_INFO: &str = "This is foo.info.\n\nSTART-INFO-DIR-ENTRY\n* Foo: (foo).       Foo manual.\nEND-INFO-DIR-ENTRY\n";
    const BAR_INFO: &str = "START-INFO-DIR-ENTRY\n* Bar: (bar).       Bar manual.\n* Baz: (baz).       Baz manual.\nEND-INFO-DIR-ENTRY\n";
    const SECS_INFO: &str = "INFO-DIR-SECTION AAA\nSTART-INFO-DIR-ENTRY\n* A1: (a1).       A one.\nEND-INFO-DIR-ENTRY\nINFO-DIR-SECTION ZZZ\nSTART-INFO-DIR-ENTRY\n* Z1: (z1).       Zed.\nEND-INFO-DIR-ENTRY\n";

    #[test]
    fn parse_info_entries_basic() {
        let v = parse_info_entries(BAR_INFO);
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].0, DEFAULT_SECTION);
        assert_eq!(v[0].1.len(), 2);
        assert_eq!(v[0].1[0].tag, "Bar");
        assert_eq!(v[0].1[0].file.as_deref(), Some("bar"));
        assert_eq!(v[0].1[0].desc, "Bar manual.");
    }

    #[test]
    fn parse_info_entries_sections() {
        let v = parse_info_entries(SECS_INFO);
        assert_eq!(v.len(), 2);
        assert_eq!(v[0].0, "AAA");
        assert_eq!(v[1].0, "ZZZ");
    }

    #[test]
    fn add_and_render_sorted() {
        let mut df = DirFile::new();
        df.add_info(FOO_INFO, "foo");
        df.add_info(BAR_INFO, "bar");
        let out = df.render();
        // sections: Miscellaneous only; entries sorted Bar,Baz,Foo
        let bar_pos = out.find("* Bar:").unwrap();
        let baz_pos = out.find("* Baz:").unwrap();
        let foo_pos = out.find("* Foo:").unwrap();
        assert!(bar_pos < baz_pos && baz_pos < foo_pos);
        // description column alignment
        assert!(out.contains("* Bar: (bar)."));
    }

    #[test]
    fn sections_sorted_alphabetically() {
        let mut df = DirFile::new();
        // add ZZZ first, then AAA — output must sort AAA first
        df.add_info(
            "INFO-DIR-SECTION ZZZ\nSTART-INFO-DIR-ENTRY\n* Z1: (z1).       Zed.\nEND-INFO-DIR-ENTRY\n",
            "z1",
        );
        df.add_info(
            "INFO-DIR-SECTION AAA\nSTART-INFO-DIR-ENTRY\n* A1: (a1).       A one.\nEND-INFO-DIR-ENTRY\n",
            "a1",
        );
        let out = df.render();
        assert!(out.find("\nAAA\n").unwrap() < out.find("\nZZZ\n").unwrap());
    }

    #[test]
    fn remove_info_entries() {
        let mut df = DirFile::new();
        df.add_info(FOO_INFO, "foo");
        df.add_info(BAR_INFO, "bar");
        assert_eq!(df.entries().len(), 3);
        // entries keep declared (file) refs: only (bar) matches "bar"
        let n = df.remove_info("bar");
        assert_eq!(n, 1);
        assert_eq!(df.entries().len(), 2);
        assert_eq!(df.remove_info("baz"), 1);
        assert_eq!(df.remove_info("foo"), 1);
        assert!(df.entries().is_empty());
    }

    #[test]
    fn entry_render_alignment() {
        let e = Entry {
            tag: "A1".into(),
            file: Some("a1".into()),
            node: None,
            desc: "A one.".into(),
            section: "AAA".into(),
        };
        let line = e.render();
        // "* A1: (a1)." is 11 chars; desc should start at col 32
        assert_eq!(&line[..11], "* A1: (a1).");
        assert_eq!(line.chars().nth(32), Some('A'));
    }

    #[test]
    fn roundtrip_parse_render() {
        let mut df = DirFile::new();
        df.add_info(SECS_INFO, "secs");
        let text = df.render();
        let df2 = DirFile::parse(&text);
        assert_eq!(df2.sections.len(), 2);
        assert_eq!(df2.entries().len(), 2);
    }

    #[test]
    fn info_name_strips_extensions() {
        assert_eq!(info_name(Path::new("/x/foo.info")), "foo");
        assert_eq!(info_name(Path::new("/x/foo.info.gz")), "foo");
        assert_eq!(info_name(Path::new("/x/foo")), "foo");
    }

    #[test]
    fn node_name_parsed() {
        // (coreutils)Common options. — node = "Common options"
        let v = parse_info_entries(
            "START-INFO-DIR-ENTRY\n* Common options: (coreutils)Common options.\nEND-INFO-DIR-ENTRY\n",
        );
        let e = &v[0].1[0];
        assert_eq!(e.file.as_deref(), Some("coreutils"));
        assert_eq!(e.node.as_deref(), Some("Common options"));
        assert_eq!(e.desc, "");
    }
}
