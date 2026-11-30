// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright (C) 2026 Logos Hub Ltd

//! The C interface (`include/swordreader.h`), which SwordKit's C layer calls. Every call catches a panic and reports it as an
//! error, so that nothing unwinds into C; the C layer then falls back to SWORD.

use crate::conf::Conf;
use crate::lex::LexModule;
use crate::verses::VerseModule;
use std::ffi::{c_char, c_int, CStr, CString};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::Path;

pub enum Reader {
    Verses(VerseModule),
    Lex(LexModule),
}

/// The opaque handle C sees.
pub struct SwrModule(Reader);

#[repr(C)]
pub struct SwrEntry {
    pub verse: u32,
    pub start: u32,
    pub length: u32,
    pub linked: u32,
}

unsafe fn str_arg<'a>(p: *const c_char) -> Option<&'a str> {
    if p.is_null() {
        None
    } else {
        CStr::from_ptr(p).to_str().ok()
    }
}

/// A Rust string as a malloc-free C string of ours (freed by `swr_free_string`); a zero byte inside ends it there.
fn c_string(s: &str) -> *mut c_char {
    let bytes = s.as_bytes();
    let cut = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
    CString::new(&bytes[..cut]).unwrap().into_raw()
}

/// # Safety
/// `name` and `root` are C strings; `keys` and `values` point to `count` C strings each.
#[no_mangle]
pub unsafe extern "C" fn swr_open(
    name: *const c_char,
    keys: *const *const c_char,
    values: *const *const c_char,
    count: c_int,
    root: *const c_char,
) -> *mut SwrModule {
    catch_unwind(AssertUnwindSafe(|| {
        let (Some(name), Some(root)) = (str_arg(name), str_arg(root)) else { return std::ptr::null_mut() };
        if count < 0 || (count > 0 && (keys.is_null() || values.is_null())) {
            return std::ptr::null_mut();
        }
        let mut pairs = Vec::with_capacity(count as usize);
        for i in 0..count as usize {
            let (Some(k), Some(v)) = (str_arg(*keys.add(i)), str_arg(*values.add(i))) else { continue };
            pairs.push((k, v));
        }
        let conf = Conf::from_pairs(name, pairs);
        let driver = conf.get("ModDrv").unwrap_or("").to_ascii_lowercase();
        let root = Path::new(root);
        let reader = match driver.as_str() {
            "ztext" | "zcom" | "rawtext" | "rawcom" => VerseModule::open_conf(root, conf).map(Reader::Verses),
            "rawld" | "rawld4" | "zld" => LexModule::open_conf(root, conf).map(Reader::Lex),
            _ => return std::ptr::null_mut(),
        };
        match reader {
            Ok(r) => Box::into_raw(Box::new(SwrModule(r))),
            Err(_) => std::ptr::null_mut(),
        }
    }))
    .unwrap_or(std::ptr::null_mut())
}

/// # Safety
/// `module` is null or a handle from `swr_open`, not used again.
#[no_mangle]
pub unsafe extern "C" fn swr_close(module: *mut SwrModule) {
    if !module.is_null() {
        let _ = catch_unwind(AssertUnwindSafe(|| drop(Box::from_raw(module))));
    }
}

/// # Safety
/// `module` is a handle from `swr_open`.
#[no_mangle]
pub unsafe extern "C" fn swr_kind(module: *const SwrModule) -> c_int {
    match module.as_ref() {
        Some(SwrModule(Reader::Verses(_))) => 1,
        Some(SwrModule(Reader::Lex(_))) => 2,
        None => 0,
    }
}

/// # Safety
/// `module` is a handle from `swr_open`.
#[no_mangle]
pub unsafe extern "C" fn swr_is_current(module: *const SwrModule) -> c_int {
    catch_unwind(AssertUnwindSafe(|| match module.as_ref() {
        Some(SwrModule(Reader::Verses(m))) => m.is_current() as c_int,
        Some(SwrModule(Reader::Lex(m))) => m.is_current() as c_int,
        None => 0,
    }))
    .unwrap_or(0)
}

/// # Safety
/// `module` is a handle from `swr_open`; `book` a C string; the out pointers are valid.
#[no_mangle]
pub unsafe extern "C" fn swr_chapter(
    module: *mut SwrModule,
    book: *const c_char,
    chapter: c_int,
    text: *mut *mut c_char,
    text_length: *mut usize,
    entries: *mut *mut SwrEntry,
    count: *mut c_int,
) -> c_int {
    if text.is_null() || text_length.is_null() || entries.is_null() || count.is_null() {
        return -1;
    }
    *text = std::ptr::null_mut();
    *entries = std::ptr::null_mut();
    *text_length = 0;
    *count = 0;
    catch_unwind(AssertUnwindSafe(|| {
        let Some(SwrModule(Reader::Verses(m))) = module.as_mut() else { return 1 };
        let Some(book) = str_arg(book) else { return -1 };
        if chapter < 1 {
            return 1;
        }
        let ch = match m.chapter(book, chapter as usize) {
            Ok(ch) => ch,
            Err(crate::verses::Error::NoSuchChapter) => return 1,
            Err(_) => return -1,
        };
        // the text with a zero byte after it, so C may treat it as a string too
        let mut bytes = ch.text.into_bytes();
        let length = bytes.len();
        bytes.push(0);
        let list: Vec<SwrEntry> = ch
            .entries
            .iter()
            .map(|e| SwrEntry { verse: e.verse as u32, start: e.start, length: e.len, linked: e.linked as u32 })
            .collect();
        *count = list.len() as c_int;
        *entries = Box::into_raw(list.into_boxed_slice()) as *mut SwrEntry;
        *text_length = length;
        *text = Box::into_raw(bytes.into_boxed_slice()) as *mut c_char;
        0
    }))
    .unwrap_or(-1)
}

/// # Safety
/// The four values a successful `swr_chapter` filled, unchanged.
#[no_mangle]
pub unsafe extern "C" fn swr_free_chapter(text: *mut c_char, text_length: usize, entries: *mut SwrEntry, count: c_int) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        if !text.is_null() {
            drop(Box::from_raw(std::ptr::slice_from_raw_parts_mut(text as *mut u8, text_length + 1)));
        }
        if !entries.is_null() && count >= 0 {
            drop(Box::from_raw(std::ptr::slice_from_raw_parts_mut(entries, count as usize)));
        }
    }));
}

/// # Safety
/// `module` is a handle from `swr_open`; `key` a C string; the out pointers are valid.
#[no_mangle]
pub unsafe extern "C" fn swr_entry(
    module: *mut SwrModule,
    key: *const c_char,
    found_key: *mut *mut c_char,
    text: *mut *mut c_char,
) -> c_int {
    if found_key.is_null() || text.is_null() {
        return -1;
    }
    *found_key = std::ptr::null_mut();
    *text = std::ptr::null_mut();
    catch_unwind(AssertUnwindSafe(|| {
        let Some(SwrModule(Reader::Lex(m))) = module.as_mut() else { return -1 };
        // a key that is not UTF-8 (SwordKit passes the app's strings, which are) is left to SWORD
        let Some(key) = str_arg(key) else { return -1 };
        match m.entry(key) {
            Ok(Some(e)) => {
                *found_key = c_string(&e.key);
                *text = c_string(&e.text);
                0
            }
            Ok(None) => 1,
            Err(_) => -1,
        }
    }))
    .unwrap_or(-1)
}

/// # Safety
/// `module` is a handle from `swr_open`; `count` is valid.
#[no_mangle]
pub unsafe extern "C" fn swr_keys(module: *mut SwrModule, count: *mut c_int) -> *mut *mut c_char {
    if count.is_null() {
        return std::ptr::null_mut();
    }
    *count = 0;
    catch_unwind(AssertUnwindSafe(|| {
        let Some(SwrModule(Reader::Lex(m))) = module.as_mut() else { return std::ptr::null_mut() };
        let Ok(keys) = m.keys() else { return std::ptr::null_mut() };
        let list: Vec<*mut c_char> = keys.iter().map(|k| c_string(k)).collect();
        *count = list.len() as c_int;
        Box::into_raw(list.into_boxed_slice()) as *mut *mut c_char
    }))
    .unwrap_or(std::ptr::null_mut())
}

/// # Safety
/// `string` is null or a string this interface returned, not freed before.
#[no_mangle]
pub unsafe extern "C" fn swr_free_string(string: *mut c_char) {
    if !string.is_null() {
        let _ = catch_unwind(AssertUnwindSafe(|| drop(CString::from_raw(string))));
    }
}

/// # Safety
/// `strings` and `count` are what `swr_keys` returned, not freed before.
#[no_mangle]
pub unsafe extern "C" fn swr_free_strings(strings: *mut *mut c_char, count: c_int) {
    if strings.is_null() || count < 0 {
        return;
    }
    let _ = catch_unwind(AssertUnwindSafe(|| {
        let list = Box::from_raw(std::ptr::slice_from_raw_parts_mut(strings, count as usize));
        for s in list.iter() {
            if !s.is_null() {
                drop(CString::from_raw(*s));
            }
        }
    }));
}
