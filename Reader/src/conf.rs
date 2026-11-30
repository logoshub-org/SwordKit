// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright (C) 2026 Logos Hub Ltd

//! A module's `.conf`: `[Name]`, then `Key=Value` lines; a value ending in a backslash goes on to the next line, and a
//! key may repeat (`GlobalOptionFilter`). Only what the reader needs is interpreted here.

use std::collections::HashMap;
use std::path::Path;

#[derive(Debug, Default)]
pub struct Conf {
    pub name: String,
    values: HashMap<String, Vec<String>>,
}

impl Conf {
    pub fn read(path: &Path) -> std::io::Result<Conf> {
        let bytes = std::fs::read(path)?;
        // most confs are UTF-8; an older one may be Latin-1, whose bytes map one to one onto the first 256 code points
        let text = String::from_utf8(bytes.clone()).unwrap_or_else(|_| bytes.iter().map(|&b| b as char).collect());
        Ok(Conf::parse(&text))
    }

    pub fn parse(text: &str) -> Conf {
        let mut conf = Conf::default();
        let mut lines = text.lines();
        while let Some(line) = lines.next() {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            if conf.name.is_empty() && trimmed.starts_with('[') && trimmed.ends_with(']') {
                conf.name = trimmed[1..trimmed.len() - 1].to_string();
                continue;
            }
            if let Some((key, value)) = line.split_once('=') {
                let mut value = value.trim_end().to_string();
                while value.ends_with('\\') {
                    value.pop();
                    match lines.next() {
                        Some(next) => value.push_str(next.trim_end()),
                        None => break,
                    }
                }
                conf.values.entry(key.trim().to_string()).or_default().push(value.trim().to_string());
            }
        }
        conf
    }

    /// A conf from its name and key-value pairs, as SWORD hands over a module's configuration (a key may repeat).
    pub fn from_pairs<'a>(name: &str, pairs: impl IntoIterator<Item = (&'a str, &'a str)>) -> Conf {
        let mut conf = Conf { name: name.to_string(), ..Conf::default() };
        for (key, value) in pairs {
            conf.values.entry(key.to_string()).or_default().push(value.to_string());
        }
        conf
    }

    /// `DataPath` as SWORD's SWMgr takes it: leading slashes and backslashes dropped, then a leading "./"; None when there
    /// is none, or when it climbs out of the library with "..", which SWORD refuses.
    pub fn data_path(&self) -> Option<&str> {
        let raw = self.get("DataPath")?;
        let p = raw.trim_start_matches(['/', '\\']);
        let p = p.strip_prefix("./").unwrap_or(p);
        if p.contains("..") {
            return None;
        }
        Some(p)
    }

    /// The first value of `key`.
    pub fn get(&self, key: &str) -> Option<&str> {
        self.values.get(key).and_then(|v| v.first()).map(String::as_str)
    }

    pub fn all(&self, key: &str) -> &[String] {
        self.values.get(key).map(Vec::as_slice).unwrap_or(&[])
    }
}

/// What a file was like when a reader opened it: its size and modification time. A module installed again (the same
/// name and folder, new files) no longer matches, so the reader is opened again (`FileStamps::current`).
#[derive(Debug, Default)]
pub struct FileStamps(Vec<(std::path::PathBuf, u64, Option<std::time::SystemTime>)>);

impl FileStamps {
    pub fn add(&mut self, path: &Path) {
        let (len, modified) = match std::fs::metadata(path) {
            Ok(m) => (m.len(), m.modified().ok()),
            Err(_) => (u64::MAX, None),
        };
        self.0.push((path.to_path_buf(), len, modified));
    }

    /// Whether every file is still as it was.
    pub fn current(&self) -> bool {
        self.0.iter().all(|(path, len, modified)| match std::fs::metadata(path) {
            Ok(m) => m.len() == *len && m.modified().ok() == *modified,
            Err(_) => false,
        })
    }
}

