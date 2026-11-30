// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright (C) 2026 Logos Hub Ltd

//! A chapter-oriented reader for SWORD Bibles and commentaries (zText, zCom, RawText, RawCom): the test crate of
//! PocketSword's D264, stage 2.
//!
//! Open a module from its conf, read a chapter as one UTF-8 buffer plus (verse, start, length) per entry, with the
//! chapter's introduction as verse 0. SWORD's 18 versifications; ZIP (zlib) compression or none; any block size;
//! UTF-8 or Latin-1.

pub mod canon;
pub mod conf;
pub mod ffi;
pub mod lex;
pub mod upper;
pub mod versification;
pub mod verses;

pub use conf::Conf;
pub use lex::{LexEntry, LexModule};
pub use versification::{system, Book, System, Testament};
pub use verses::{Chapter, Entry, Error, VerseModule};
