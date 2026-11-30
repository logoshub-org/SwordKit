// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright (C) 2026 Logos Hub Ltd
//
// The C interface of SwordKit's reader (Reader/, Rust): reads SWORD modules without SWORD, byte for byte as SWORD reads them.
// Used by the C layer (sword_flat_ext.cpp), which asks it first and falls back to SWORD for whatever it does not read.
// Strings are UTF-8 and end with a zero byte; what a call returns is freed with the matching swr_free_* call. A handle is not
// to be used from two threads at once (the C layer holds the module's lock).

#ifndef SWORDREADER_H
#define SWORDREADER_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef struct swr_module swr_module;

/// Opens a module from SWORD's configuration of it: its name, `count` key-value pairs (a key may repeat), and the library
/// folder its DataPath is relative to (SWORD's PrefixPath). Null when the reader does not read the module (a driver,
/// compression, encoding, versification or cipher it does not handle, or files it cannot open): leave it to SWORD.
swr_module *swr_open(const char *name, const char *const *keys, const char *const *values, int count, const char *root);

void swr_close(swr_module *module);

/// 1 when the module's files are still the ones it opened; 0 when one was replaced, changed or removed (a module installed
/// again under the same name): close it and open it again.
int swr_is_current(const swr_module *module);

/// 1 for a Bible or commentary, 2 for a dictionary, lexicon or devotional.
int swr_kind(const swr_module *module);

/// One entry of a chapter: its verse (0 for the chapter's introduction), where its text is in the chapter's buffer, and
/// whether it is a link (it shares the previous entry's text: a note on a range of verses).
struct swr_entry {
	uint32_t verse;
	uint32_t start;
	uint32_t length;
	uint32_t linked;
};

/// A chapter of a Bible or commentary: `book` is an OSIS id ("Ps"). Fills `text` (`text_length` bytes, decoded as SwordKit
/// decodes: UTF-8, or Windows-1252 for a module that is not UTF-8) and `entries` (`count` of them, from verse 0). Returns 0;
/// 1 when the module has no such chapter or is not verse-keyed; -1 on an error (nothing to free).
int swr_chapter(swr_module *module, const char *book, int chapter, char **text, size_t *text_length,
		struct swr_entry **entries, int *count);

void swr_free_chapter(char *text, size_t text_length, struct swr_entry *entries, int count);

/// A dictionary's entry for `key`, as SwordKit's swx_read_entry finds it. Returns 0 and fills `found_key` and `text` (free
/// each with swr_free_string); 1 when there is none; -1 on an error or for a module that is not a dictionary.
int swr_entry(swr_module *module, const char *key, char **found_key, char **text);

/// A dictionary's keys, as SwordKit's swx_dictionary_keys lists them: `count` strings (free with swr_free_strings); null on
/// an error or for a module that is not a dictionary.
char **swr_keys(swr_module *module, int *count);

void swr_free_string(char *string);

void swr_free_strings(char **strings, int count);

#ifdef __cplusplus
}
#endif

#endif
