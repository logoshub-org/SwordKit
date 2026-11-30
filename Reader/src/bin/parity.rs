// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright (C) 2026 Logos Hub Ltd

//! Compares every index entry this crate reads with SWORD's, as `mod2imp` exports them (raw, in index order).
//!
//! usage: parity <module root> <conf> <mod2imp output>
//!   SWORD_PATH=<module root> mod2imp <Module> > module.imp

use std::path::Path;
use swordreader::{Testament, VerseModule};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 4 {
        eprintln!("usage: parity <module root> <conf> <mod2imp output>");
        std::process::exit(2);
    }
    let mut module = VerseModule::open(Path::new(&args[1]), Path::new(&args[2])).unwrap_or_else(|e| {
        eprintln!("cannot open: {e}");
        std::process::exit(1)
    });
    let theirs = read_imp(&args[3], module.is_unicode());
    let ours = ours(&mut module);

    // By key: mod2imp lists every entry of a Bible, but leaves a commentary's empty entries out, so an entry SWORD does
    // not list must be empty in ours; and every entry SWORD lists must be one of ours.
    let their_text: std::collections::HashMap<&str, &str> = theirs.iter().map(|(k, t)| (k.as_str(), t.as_str())).collect();
    let our_keys: std::collections::HashSet<&str> = ours.iter().map(|(k, _)| k.as_str()).collect();
    let (mut same, mut trailing, mut edges, mut absent_empty, mut absent_linked, mut past_end) = (0, 0, 0, 0, 0, 0);
    let mut differ = Vec::new();
    for (key, (text, linked, past)) in &ours {
        match their_text.get(key.as_str()) {
            Some(t) if *t == text => same += 1,
            // an uncompressed module whose index stops short (FarFLB, MAK, Spurious: Malachi 4:6): SWORD's RawVerse
            // reads the missing record into uninitialised variables and returns whatever lies there; ours is empty
            Some(_) if *past && text.is_empty() => past_end += 1,
            Some(t) if *t == text.trim_end() => trailing += 1,
            Some(t) if t.trim() == text.trim() => edges += 1,
            Some(t) => differ.push(format!("{key}\n  ours:  {:?}\n  SWORD: {:?}", tail(text), tail(t))),
            None if text.is_empty() => absent_empty += 1,
            None if *linked => absent_linked += 1,
            None => differ.push(format!("{key}: not listed by SWORD, ours has {:?}", tail(text))),
        }
    }
    for (k, _) in &theirs {
        if !our_keys.contains(k.as_str()) {
            differ.push(format!("{k}: listed by SWORD, not ours"));
        }
    }
    println!(
        "{}: {} entries; {} the same; {} empty and {} links, not listed by SWORD; {} past the index's end, where SWORD reads at random; {} differ only by trailing whitespace SWORD removes; {} by other edge whitespace; {} otherwise",
        module.conf.name,
        ours.len(),
        same,
        absent_empty,
        absent_linked,
        past_end,
        trailing,
        edges,
        differ.len()
    );
    for d in differ.iter().take(10) {
        println!("{d}");
    }
    std::process::exit(if differ.is_empty() { 0 } else { 1 });
}

/// Our entries with mod2imp's keys: the module heading once, each testament's heading, then each book's
/// introduction ("Genesis 0:0"), each chapter's ("Genesis 1:0") and its verses.
fn ours(module: &mut VerseModule) -> Vec<(String, (String, bool, bool))> {
    let mut out = Vec::new();
    // (text, a link, past the end of the module's index)
    let text = |m: &mut VerseModule, t: Testament, i: usize| -> (String, bool, bool) {
        let (bytes, linked) = m.raw_entry(t, i).unwrap_or_else(|e| panic!("{t:?} entry {i}: {e}"));
        (String::from_utf8_lossy(&bytes).into_owned(), linked, i >= m.index_entries(t))
    };
    for testament in [Testament::Old, Testament::New] {
        // SWORD lists no testament the versification has no books in (MT and Leningrad have no New Testament)
        // (a module without a testament's files, WH2006's Old Testament, is listed: every entry empty)
        if !module.system.books.iter().any(|b| b.testament == testament) {
            continue;
        }
        if testament == Testament::Old {
            out.push(("[ Module Heading ]".to_string(), text(module, testament, 0)));
        }
        out.push((format!("[ Testament {} Heading ]", testament.number()), text(module, testament, 1)));
        for book in module.system.books.iter().filter(|b| b.testament == testament) {
            out.push((format!("{} 0:0", book.name), text(module, testament, book.entry as usize)));
            for chapter in 1..=book.chapters() {
                for verse in 0..=book.verse_counts[chapter - 1] as usize {
                    let i = book.entry_of(chapter, verse).unwrap();
                    out.push((format!("{} {chapter}:{verse}", book.name), text(module, testament, i)));
                }
            }
        }
    }
    out
}

/// mod2imp's output: "$$$key" lines, each followed by its entry's text (which may run over several lines).
/// mod2imp writes the raw bytes; they are decoded as SwordKit decodes them (UTF-8 when the module says so and they
/// are valid, else Windows-1252), entry by entry.
fn read_imp(path: &str, unicode: bool) -> Vec<(String, String)> {
    let bytes = std::fs::read(path).expect("cannot read the mod2imp output");
    let mut decoded = Vec::with_capacity(bytes.len());
    for line in bytes.split_inclusive(|&b| b == b'\n') {
        if unicode && std::str::from_utf8(line).is_ok() {
            decoded.extend_from_slice(line);
        } else {
            swordreader::verses::windows1252_to_utf8(line, &mut decoded);
        }
    }
    let content = String::from_utf8(decoded).expect("decoded");
    let mut lines: Vec<&str> = content.split('\n').collect();
    // every entry ends with a newline, and mod2imp writes one more at the end of the file
    for _ in 0..2 {
        if lines.last() == Some(&"") {
            lines.pop();
        }
    }
    let mut out: Vec<(String, Vec<&str>)> = Vec::new();
    for line in lines {
        if let Some(key) = line.strip_prefix("$$$") {
            out.push((key.to_string(), Vec::new()));
        } else if let Some(last) = out.last_mut() {
            last.1.push(line);
        }
    }
    out.into_iter().map(|(k, t)| (k, t.join("\n"))).collect()
}

fn tail(s: &str) -> String {
    let n = s.chars().count();
    if n > 60 { "…".to_string() + &s.chars().skip(n - 60).collect::<String>() } else { s.to_string() }
}
