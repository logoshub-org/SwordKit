// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright (C) 2026 Logos Hub Ltd

//! The tables against SWORD's facts and the real index files, and known verses from local modules. A test whose module
//! is not on this Mac says so and passes (the modules are not part of the crate).

use std::path::{Path, PathBuf};
use swordreader::{system, Testament, VerseModule};

fn home(rel: &str) -> PathBuf {
    Path::new(&std::env::var("HOME").unwrap()).join(rel)
}

fn open(root: &str, conf: &str) -> Option<VerseModule> {
    let root = home(root);
    let conf = root.join(conf);
    if !conf.exists() {
        eprintln!("skipped: {} is not here", conf.display());
        return None;
    }
    Some(VerseModule::open(&root, &conf).expect("open"))
}

#[test]
fn kjv_and_nrsv_tables() {
    let kjv = system(None).unwrap();
    assert_eq!(kjv.name, "KJV");
    assert_eq!(kjv.books.len(), 66);
    assert_eq!(kjv.verse_count(), 31102);
    let nrsv = system(Some("NRSV")).unwrap();
    assert_eq!(nrsv.books.len(), 66);
    assert_eq!(swordreader::canon::SYSTEMS.len(), 18);
    assert!(system(Some("Synodal")).is_some());
    assert!(system(Some("SynodalP")).is_none()); // not registered in SWORD either
    // SWORD's NRSV differs from its KJV in two chapters only (it keeps 2 Corinthians 13 at 14 verses)
    assert_eq!(nrsv.verse_count(), 31104);
    let verses = |s: &swordreader::System, b: &str, c: usize| s.book(b).unwrap().1.verse_counts[c - 1];
    assert_eq!((verses(kjv, "2Cor", 13), verses(nrsv, "2Cor", 13)), (14, 14));
    assert_eq!((verses(kjv, "3John", 1), verses(nrsv, "3John", 1)), (14, 15));
    assert_eq!((verses(kjv, "Rev", 12), verses(nrsv, "Rev", 12)), (17, 18));
    // the first entries: module heading 0, testament heading 1, Genesis 2, Genesis 1:0 3, Genesis 1:1 4
    let (_, gen) = kjv.book("Gen").unwrap();
    assert_eq!((gen.entry, gen.entry_of(1, 0), gen.entry_of(1, 1)), (2, Some(3), Some(4)));
    assert_eq!(gen.entry_of(1, 32), None);
    assert_eq!(gen.entry_of(51, 1), None);
}

#[test]
fn kjv_reads() {
    let Some(mut m) = open("source/ScriptureViewer/TestModules/KJV", "mods.d/kjv.conf") else { return };
    assert_eq!(m.system.name, "KJV");
    // the table's entries fill the index exactly
    assert_eq!((m.index_entries(Testament::Old), m.index_entries(Testament::New)), (24115, 8246));
    let ps = m.chapter("Ps", 119).unwrap();
    assert_eq!(ps.entries.len(), 177);
    assert!(ps.verse(176).unwrap().contains("astray"));
    let john = m.chapter("John", 3).unwrap();
    assert!(john.verse(16).unwrap().contains("loved"));
    assert!(m.chapter("Ps", 151).is_err());
}

#[test]
fn geneva_reads_with_nrsv() {
    let Some(mut m) = open("source/pocketsword-dumps/modules/Geneva1599", "mods.d/geneva1599.conf") else { return };
    assert_eq!(m.system.name, "NRSV");
    assert_eq!((m.index_entries(Testament::Old), m.index_entries(Testament::New)), (24115, 8248));
    assert!(m.chapter("Gen", 1).unwrap().verse(1).unwrap().starts_with("In the beginning God created the heauen"));
    // NRSV's Revelation 12 has 18 verses
    assert_eq!(m.chapter("Rev", 12).unwrap().entries.len(), 19);
}

/// Every module downloaded for the versification check (pocketsword-dumps/modules/v11n): its system is the one its conf
/// names (or KJV for a name SWORD does not register), and its index is the table's size (or shorter: SWORD reads the
/// missing end as empty).
#[test]
fn every_versification_module_fits_its_table() {
    let dir = home("source/pocketsword-dumps/modules/v11n");
    let Ok(list) = std::fs::read_dir(&dir) else {
        eprintln!("skipped: {} is not here", dir.display());
        return;
    };
    let mut seen = 0;
    for entry in list.flatten() {
        let root = entry.path();
        let Some(conf) = std::fs::read_dir(root.join("mods.d")).ok().and_then(|mut d| d.next()).and_then(|e| e.ok()).map(|e| e.path())
        else {
            continue;
        };
        let mut m = VerseModule::open(&root, &conf).unwrap_or_else(|e| panic!("{}: {e}", root.display()));
        let named = m.conf.get("Versification").unwrap_or("KJV").to_string();
        assert!(m.system.name == named || (system(Some(&named)).is_none() && m.system.name == "KJV"), "{named}");
        for t in [Testament::Old, Testament::New] {
            let (have, table) = (m.index_entries(t), m.system.index_entries(t));
            assert!(have <= table.max(1), "{} {t:?}: {have} entries, table {table}", m.conf.name);
        }
        let first = &m.system.books[0];
        assert!(m.chapter_of(first, 1).unwrap().entries.len() == first.verse_counts[0] as usize + 1);
        seen += 1;
    }
    eprintln!("{seen} modules checked");
}

/// A commentary (zCom) with notes on ranges of verses: the shared note is each verse's text, and the later verses of a
/// range are marked as links.
#[test]
fn commentary_links() {
    let Some(mut m) = open("source/pocketsword-dumps/modules/zcom/MHCC", "mods.d/mhcc.conf") else { return };
    let gen = m.chapter("Gen", 1).unwrap();
    let (v1, v2, v3) = (&gen.entries[1], &gen.entries[2], &gen.entries[3]);
    assert!(!v1.linked && v2.linked && !v3.linked);
    assert_eq!(gen.verse(1), gen.verse(2));
    assert_ne!(gen.verse(2), gen.verse(3));
}

/// BlockType=CHAPTER names the files .czs, .czv, .czz.
#[test]
fn chapter_blocks() {
    let Some(mut m) = open("source/pocketsword-dumps/modules/zcom/Catena", "mods.d/catena.conf") else { return };
    let ch = m.chapter("Matt", 5).unwrap();
    assert_eq!(ch.entries.len(), 49);
    assert!(!ch.text.is_empty());
}

/// The bundled MHCC is RawCom (uncompressed) and names no encoding (Latin-1 to SWORD); it reads, with its links, as
/// UTF-8. Unzipped from PocketSword's Shared/Resources/MHCC.zip into a temporary folder.
#[test]
fn bundled_mhcc_rawcom() {
    let zip = home("source/pocketsword/Shared/Resources/MHCC.zip");
    if !zip.exists() {
        eprintln!("skipped: {} is not here", zip.display());
        return;
    }
    let root = std::env::temp_dir().join(format!("swordreader-mhcc-{}", std::process::id()));
    let status = std::process::Command::new("unzip").args(["-q", "-o"]).arg(&zip).arg("-d").arg(&root).status().unwrap();
    assert!(status.success());
    let mut m = VerseModule::open(&root, &root.join("mods.d/mhcc.conf")).unwrap();
    assert!(!m.is_unicode());
    let gen = m.chapter("Gen", 1).unwrap();
    assert_eq!(gen.entries.len(), 32);
    assert!(gen.entries.iter().any(|e| e.linked));
    assert!(!gen.verse(1).unwrap().is_empty());
    let john = m.chapter("John", 3).unwrap();
    assert!(john.text.len() > 1000);
    std::fs::remove_dir_all(&root).ok();
}

/// A RawText module with a New Testament only: the Old Testament reads as empty, as in SWORD.
#[test]
fn rawtext_new_testament_only() {
    let Some(mut m) = open("source/pocketsword-dumps/modules/raw/WH2006", "mods.d/wh2006.conf") else { return };
    assert_eq!((m.index_entries(Testament::Old), m.index_entries(Testament::New)), (0, 8246));
    assert!(m.chapter("Gen", 1).unwrap().text.is_empty());
    assert!(!m.chapter("John", 1).unwrap().verse(1).unwrap().is_empty());
}

#[test]
fn windows_1252() {
    let mut out = Vec::new();
    swordreader::verses::windows1252_to_utf8(&[b'a', 0x93, b'b', 0x94, 0x96, 0xE9, 0x81], &mut out);
    assert_eq!(String::from_utf8(out).unwrap(), "a\u{201C}b\u{201D}\u{2013}é\u{81}");
}

/// Unzips one of PocketSword's bundled modules into a fresh temporary folder; None when the zip is not on this Mac.
fn bundled(name: &str) -> Option<PathBuf> {
    let zip = home(&format!("source/pocketsword/Shared/Resources/{name}.zip"));
    if !zip.exists() {
        eprintln!("skipped: {} is not here", zip.display());
        return None;
    }
    let root = std::env::temp_dir().join(format!("swordreader-{name}-{}", std::process::id()));
    let status = std::process::Command::new("unzip").args(["-q", "-o"]).arg(&zip).arg("-d").arg(&root).status().unwrap();
    assert!(status.success());
    Some(root)
}

fn conf_in(root: &Path) -> PathBuf {
    std::fs::read_dir(root.join("mods.d")).unwrap().flatten().next().unwrap().path()
}

/// The bundled Strong's dictionaries (RawLD4): a number finds its entry however it is written, as SwordKit finds it.
#[test]
fn strongs_lookups() {
    let Some(root) = bundled("strongsrealgreek") else { return };
    let mut m = swordreader::LexModule::open(&root, &conf_in(&root)).unwrap();
    let forms = ["26", "0026", "00026"];
    let found: Vec<_> = forms.iter().map(|k| m.entry(k).unwrap().map(|e| e.key)).collect();
    assert!(found.iter().all(|k| k.as_deref() == Some("00026")), "{found:?}");
    // this module's keys are bare numbers: "G26" is not found, by SwordKit either (the app drops the letter first)
    assert!(m.entry("G26").unwrap().is_none());
    assert!(m.entry("26").unwrap().unwrap().text.contains("[A)GA/PH]"));
    assert!(m.entry("99999").unwrap().is_none());
    assert_eq!(m.keys().unwrap().len(), 5624);
    std::fs::remove_dir_all(&root).ok();
}

/// The bundled devotionals: a day by its "MM.DD" key (not padded as a Strong's number); a key that is not there.
#[test]
fn devotional_days() {
    for (name, count) in [("SME", 366), ("C365", 366), ("MCheyne", 379)] {
        let Some(root) = bundled(name) else { return };
        let mut m = swordreader::LexModule::open(&root, &conf_in(&root)).unwrap();
        let day = m.entry("12.25").unwrap().unwrap_or_else(|| panic!("{name} 12.25"));
        assert_eq!(day.key, "12.25");
        assert!(!day.text.is_empty());
        assert!(m.entry("13.45").unwrap().is_none());
        assert_eq!(m.keys().unwrap().len(), count, "{name}");
        std::fs::remove_dir_all(&root).ok();
    }
}

/// zLD (compressed), Latin-1: Robinson's morphology codes, looked up case-blind.
#[test]
fn robinson_codes() {
    let Some(root) = bundled("Robinson") else { return };
    let mut m = swordreader::LexModule::open(&root, &conf_in(&root)).unwrap();
    assert!(!m.is_unicode());
    let upper = m.entry("V-PAI-3S").unwrap().unwrap();
    assert_eq!(m.entry("v-pai-3s").unwrap().unwrap(), upper);
    std::fs::remove_dir_all(&root).ok();
}

/// A module whose keys are case sensitive (RusCARSDict) and one whose numbers are not padded (ZhEnglish): every key
/// listed finds itself.
#[test]
fn every_key_finds_itself() {
    for (dir, conf) in [
        ("source/pocketsword-dumps/modules/lexdict/RusCARSDict", "mods.d/ruscarsdict.conf"),
        ("source/pocketsword-dumps/modules/lexdict/ZhEnglish", "mods.d/zhenglish.conf"),
    ] {
        let root = home(dir);
        if !root.join(conf).exists() {
            eprintln!("skipped: {dir} is not here");
            continue;
        }
        let mut m = swordreader::LexModule::open(&root, &root.join(conf)).unwrap();
        let keys = m.keys().unwrap();
        for k in keys.iter().filter(|k| !k.is_empty()).take(3000) {
            let e = m.entry(k).unwrap().unwrap_or_else(|| panic!("{dir}: {k}"));
            assert_eq!(swordreader::lex::normalised_key(&e.key), swordreader::lex::normalised_key(k));
        }
    }
}

/// A module installed again (a file of it replaced or touched) is no longer current, so SwordKit opens it afresh.
#[test]
fn a_replaced_module_is_not_current() {
    let src = home("source/pocketsword-dumps/modules/Geneva1599");
    if !src.join("mods.d/geneva1599.conf").exists() {
        eprintln!("skipped: Geneva1599 is not here");
        return;
    }
    let root = std::env::temp_dir().join(format!("swordreader-stamps-{}", std::process::id()));
    let status = std::process::Command::new("cp").arg("-R").arg(&src).arg(&root).status().unwrap();
    assert!(status.success());
    let mut m = VerseModule::open(&root, &root.join("mods.d/geneva1599.conf")).unwrap();
    assert!(m.is_current());
    assert!(m.chapter("John", 3).is_ok());
    let index = root.join("modules/texts/ztext/geneva1599/nt.bzv");
    let file = std::fs::OpenOptions::new().write(true).open(&index).unwrap();
    file.set_modified(std::time::SystemTime::now() + std::time::Duration::from_secs(60)).unwrap();
    assert!(!m.is_current());
    std::fs::remove_dir_all(&root).ok();
}
