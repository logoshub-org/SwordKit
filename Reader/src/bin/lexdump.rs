// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright (C) 2026 Logos Hub Ltd

//! A dictionary, in the formats `sword_probe` prints SWORD's (newlines and tabs escaped):
//!   --walk     every entry as SWORD steps through them: key, a tab, text
//!   --keys     the keys as SwordKit lists them
//!   --entries  each key read from stdin as SwordKit's swx_read_entry finds it: asked, found key or "-", text
//!
//! usage: lexdump <module root> <conf> --walk | --keys | --entries

use std::io::BufRead;
use std::path::Path;
use swordreader::LexModule;

fn escaped(s: &str) -> String {
    s.replace('\n', "\\n").replace('\t', "\\t")
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 4 {
        eprintln!("usage: lexdump <module root> <conf> --walk | --keys | --entries");
        std::process::exit(2);
    }
    let mut m = LexModule::open(Path::new(&args[1]), Path::new(&args[2])).unwrap_or_else(|e| {
        eprintln!("cannot open: {e}");
        std::process::exit(1)
    });
    match args[3].as_str() {
        "--walk" => {
            for e in m.walk().expect("walk") {
                println!("{}\t{}", escaped(&e.key), escaped(&e.text));
            }
        }
        "--keys" => {
            for k in m.keys().expect("keys") {
                println!("{}", escaped(&k));
            }
        }
        "--entries" => {
            for line in std::io::stdin().lock().lines() {
                let key = line.expect("stdin");
                let key = key.trim_end_matches('\r');
                match if key.is_empty() { Ok(None) } else { m.entry(key) } {
                    Ok(Some(e)) => println!("{}\t{}\t{}", escaped(key), escaped(&e.key), escaped(&e.text)),
                    Ok(None) => println!("{}\t-\t", escaped(key)),
                    Err(err) => println!("{}\tERROR {err}\t", escaped(key)),
                }
            }
        }
        _ => {
            eprintln!("unknown mode {}", args[3]);
            std::process::exit(2);
        }
    }
}
