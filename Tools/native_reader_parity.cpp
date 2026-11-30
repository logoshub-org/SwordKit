// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright (C) 2026 Logos Hub Ltd
//
// The reader (Reader/) against SWORD, through the C layer itself (sword_flat_ext.cpp): every chapter of a Bible or commentary
// read with swx_read_chapter, and a dictionary's swx_dictionary_keys and a swx_read_entry for every key (and its other forms),
// once with the reader off (SWORD) and once with it on, compared field by field. Built and run on the Mac by
// Tools/run_native_reader_parity.sh.
//
// usage: native_reader_parity <module folder> <Module> [<module folder> <Module> ...]
// Exit status: 0 when everything is the same.

#include "../Core/sword_flat_ext.h"
#include <flatapi.h>

#include <cctype>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <string>
#include <vector>

namespace {

std::string configEntry(SWXHANDLE module, const char *key) {
	char *value = 0;
	std::string result;
	if(swx_module_config_entry(module, key, &value) == 0 && value) {
		result = value;
	}
	free(value);
	return result;
}

struct Chapter {
	int status = 0;
	std::string book;
	int chapter = 0;
	std::vector<std::string> texts;
};

Chapter readChapter(SWXHANDLE module, const std::string &reference) {
	Chapter c;
	struct swx_chapter out;
	c.status = swx_read_chapter(module, reference.c_str(), 0, &out);
	if(c.status == 0) {
		c.book = out.osis_book ? out.osis_book : "";
		c.chapter = out.chapter;
		for(int i = 0; i < out.count; ++i) {
			c.texts.push_back(out.verses[i].text ? out.verses[i].text : "");
		}
		swx_free_chapter(&out);
	}
	return c;
}

std::vector<std::string> keys(SWXHANDLE module) {
	int count = 0;
	char **list = swx_dictionary_keys(module, &count);
	std::vector<std::string> result;
	for(int i = 0; i < count; ++i) {
		result.push_back(list[i] ? list[i] : "");
	}
	swx_free_strings(list, count);
	return result;
}

std::string entry(SWXHANDLE module, const std::string &key) {
	char *found = 0;
	char *raw = 0;
	const int status = swx_read_entry(module, key.c_str(), &found, &raw);
	std::string result = std::to_string(status) + "\t" + (found ? found : "") + "\t" + (raw ? raw : "");
	free(found);
	free(raw);
	return result;
}

std::string clip(const std::string &s) {
	return s.size() > 100 ? s.substr(0, 100) + "..." : s;
}

int compareBible(SWXHANDLE module, const std::string &name) {
	std::string v11n = configEntry(module, "Versification");
	if(v11n.empty()) {
		v11n = "KJV";
	}
	struct swx_versification books;
	if(swx_versification_books(v11n.c_str(), &books) != 0) {
		printf("%s: no versification %s\n", name.c_str(), v11n.c_str());
		return 1;
	}
	int chapters = 0, entries = 0, differ = 0;
	for(int b = 0; b < books.count; ++b) {
		for(int c = 1; c <= books.books[b].chapters; ++c) {
			const std::string reference = std::string(books.books[b].osis_name) + " " + std::to_string(c);
			swx_set_native_reader(0);
			Chapter sword = readChapter(module, reference);
			swx_set_native_reader(1);
			Chapter ours = readChapter(module, reference);
			++chapters;
			entries += (int)sword.texts.size();
			if(sword.status != ours.status || sword.book != ours.book || sword.chapter != ours.chapter
					|| sword.texts != ours.texts) {
				if(differ++ < 5) {
					printf("  %s: SWORD %d %s %d (%zu entries), reader %d %s %d (%zu entries)\n", reference.c_str(), sword.status,
							sword.book.c_str(), sword.chapter, sword.texts.size(), ours.status, ours.book.c_str(), ours.chapter,
							ours.texts.size());
					for(size_t i = 0; i < sword.texts.size() && i < ours.texts.size(); ++i) {
						if(sword.texts[i] != ours.texts[i]) {
							printf("    entry %zu\n      SWORD:  %s\n      reader: %s\n", i, clip(sword.texts[i]).c_str(), clip(ours.texts[i]).c_str());
							break;
						}
					}
				}
			}
		}
	}
	swx_free_versification(&books);
	printf("%s (%s): %d chapters, %d entries, %d differ\n", name.c_str(), v11n.c_str(), chapters, entries, differ);
	return differ ? 1 : 0;
}

int compareDictionary(SWXHANDLE module, const std::string &name) {
	swx_set_native_reader(0);
	const std::vector<std::string> swordKeys = keys(module);
	swx_set_native_reader(1);
	const std::vector<std::string> ourKeys = keys(module);
	int differ = swordKeys == ourKeys ? 0 : 1;
	if(differ) {
		printf("  the key lists differ: SWORD %zu, reader %zu\n", swordKeys.size(), ourKeys.size());
	}
	// every key, lower-cased, and without leading zeros, and some forms that are not there
	std::vector<std::string> asked;
	for(const std::string &k : swordKeys) {
		asked.push_back(k);
		std::string lower = k;
		for(char &ch : lower) ch = (char)tolower((unsigned char)ch);
		asked.push_back(lower);
		size_t nonZero = k.find_first_not_of('0');
		if(nonZero != 0 && nonZero != std::string::npos) asked.push_back(k.substr(nonZero));
	}
	const char *extra[] = { "26", "G26", "H430", "0430", "3056", "love", "zzz", "1.1", "12.25", "13.45", " 26 ", "a" };
	for(const char *e : extra) asked.push_back(e);
	std::vector<std::string> swordEntries, ourEntries;
	swx_set_native_reader(0);
	for(const std::string &k : asked) swordEntries.push_back(entry(module, k));
	swx_set_native_reader(1);
	for(const std::string &k : asked) ourEntries.push_back(entry(module, k));
	int entryDiffer = 0;
	for(size_t i = 0; i < asked.size(); ++i) {
		if(swordEntries[i] != ourEntries[i] && entryDiffer++ < 5) {
			printf("  \"%s\"\n    SWORD:  %s\n    reader: %s\n", asked[i].c_str(), clip(swordEntries[i]).c_str(), clip(ourEntries[i]).c_str());
		}
	}
	printf("%s: %zu keys (%s), %zu lookups, %d differ\n", name.c_str(), swordKeys.size(), differ ? "DIFFERENT" : "same",
			asked.size(), entryDiffer);
	return (differ || entryDiffer) ? 1 : 0;
}

}  // namespace

int main(int argc, char **argv) {
	if(argc < 3 || argc % 2 == 0) {
		fprintf(stderr, "usage: native_reader_parity <module folder> <Module> [<module folder> <Module> ...]\n");
		return 2;
	}
	int failed = 0;
	for(int a = 1; a + 1 < argc; a += 2) {
		SWHANDLE manager = org_crosswire_sword_SWMgr_newWithPath(argv[a]);
		SWHANDLE module = org_crosswire_sword_SWMgr_getModuleByName(manager, argv[a + 1]);
		if(!module) {
			printf("%s: not found in %s\n", argv[a + 1], argv[a]);
			failed = 1;
			continue;
		}
		swx_set_native_reader(1);
		const int native = swx_module_read_natively(module);
		const std::string driver = configEntry(module, "ModDrv");
		if(!native) {
			printf("%s (%s): not read by the reader; SWORD reads it\n", argv[a + 1], driver.c_str());
		} else {
			std::string d = driver;
			for(char &ch : d) ch = (char)tolower((unsigned char)ch);
			const bool lex = d == "rawld" || d == "rawld4" || d == "zld";
			failed |= lex ? compareDictionary(module, argv[a + 1]) : compareBible(module, argv[a + 1]);
		}
		org_crosswire_sword_SWMgr_delete(manager);
	}
	return failed;
}
