//! Multilingual in-memory search (`packages/util/text-search`, the original's
//! `TextSearchIndex`), used by the workspace picker and, later, sidebar search.
//!
//! `fuzzy` keys (names, titles) match as a substring or as an in-order
//! subsequence that starts at a word start; `substring` keys (paths, ids)
//! match only contiguously. Case, width (NFKC), U+0300–U+036F diacritics and
//! stroked letters (`ł`, `ø`, ...) are ignored. Every whitespace-separated
//! term must match some key. Each term scores by its best tier: fuzzy prefix
//! (4), fuzzy substring (3), fuzzy subsequence (2 + a score below 1),
//! substring key (1); items sort by total score, build order on ties.
//!
//! Known difference: the original scores the subsequence tier with
//! fuzzysort; here a subsequence scores by its compactness (matched
//! characters over the span they cover). Both stay inside the tier, so only
//! the order among subsequence-only hits can differ.
use unicode_normalization::UnicodeNormalization;

const FUZZY_PREFIX: f64 = 4.0;
const FUZZY_SUBSTRING: f64 = 3.0;
const FUZZY_SUBSEQUENCE: f64 = 2.0;
const SUBSTRING: f64 = 1.0;

/// The text one item offers to a search; empty values never match.
#[derive(Debug, Clone, Default)]
pub struct SearchKeys {
    pub fuzzy: Vec<String>,
    pub substring: Vec<String>,
}

fn stroked(c: char) -> Option<char> {
    Some(match c {
        'ø' => 'o',
        'Ø' => 'O',
        'ł' => 'l',
        'Ł' => 'L',
        'đ' | 'ð' => 'd',
        'Đ' | 'Ð' => 'D',
        'ı' => 'i',
        'ħ' => 'h',
        'Ħ' => 'H',
        'ŧ' => 't',
        'Ŧ' => 'T',
        _ => return None,
    })
}

/// Width- and diacritic-insensitive form that keeps case (camel humps stay).
pub fn strip(value: &str) -> String {
    if value.bytes().all(|b| (0x20..=0x7e).contains(&b)) {
        return value.to_owned();
    }
    let decomposed: String = value.nfkd().filter(|c| !('\u{300}'..='\u{36f}').contains(c)).collect();
    decomposed.nfkc().map(|c| stroked(c).unwrap_or(c)).collect()
}

/// Case-, width- and diacritic-insensitive form for substring tests.
pub fn fold(value: &str) -> String {
    strip(value).to_lowercase()
}

/// Scripts written without spaces between words: each character starts a word.
fn unspaced(c: char) -> bool {
    matches!(c as u32,
        0x1100..=0x11FF | 0x3130..=0x318F | 0xAC00..=0xD7AF | 0xA960..=0xA97F | 0xD7B0..=0xD7FF // Hangul
        | 0x3040..=0x309F // Hiragana
        | 0x30A0..=0x30FF | 0x31F0..=0x31FF | 0xFF66..=0xFF9F // Katakana
        | 0x2E80..=0x2FDF | 0x3005 | 0x3007 | 0x3021..=0x3029 | 0x3038..=0x303B
        | 0x3400..=0x4DBF | 0x4E00..=0x9FFF | 0xF900..=0xFAFF | 0x20000..=0x323AF // Han
    )
}

fn word_char(c: char) -> bool {
    c.is_alphanumeric()
}

/// Whether `chars[index]` starts a word: after a separator, at a camel-case
/// hump, or in an unspaced script.
fn word_start(chars: &[char], index: usize) -> bool {
    if index == 0 {
        return true;
    }
    let (c, previous) = (chars[index], chars[index - 1]);
    !word_char(previous) || unspaced(c) || (c.is_uppercase() && previous.is_lowercase())
}

fn lower(c: char) -> char {
    c.to_lowercase().next().unwrap_or(c)
}

#[derive(Debug, Clone)]
struct PreparedName {
    chars: Vec<char>,
    folded: String,
}

#[derive(Debug, Clone)]
struct PreparedKeys {
    fuzzy: Vec<PreparedName>,
    substring: Vec<String>,
}

struct Term {
    chars: Vec<char>,
    folded: String,
}

/// The best subsequence score in [0, 1) of `term` in `name`, starting at a
/// word start whose character equals the term's first character.
fn subsequence_score(term: &Term, name: &PreparedName) -> Option<f64> {
    let first = lower(*term.chars.first()?);
    let mut best: Option<f64> = None;
    for start in 0..name.chars.len() {
        if lower(name.chars[start]) != first || !word_start(&name.chars, start) {
            continue;
        }
        let mut at = start;
        let mut matched = 0;
        for &c in &term.chars {
            let c = lower(c);
            while at < name.chars.len() && lower(name.chars[at]) != c {
                at += 1;
            }
            if at == name.chars.len() {
                break;
            }
            matched += 1;
            at += 1;
        }
        if matched == term.chars.len() {
            let span = (at - start) as f64;
            let score = (term.chars.len() as f64 / span).min(0.99);
            best = Some(best.map_or(score, |best: f64| best.max(score)));
        }
    }
    best
}

fn term_score(term: &Term, keys: &PreparedKeys) -> Option<f64> {
    let mut best: Option<f64> = None;
    let mut take = |score: f64| best = Some(best.map_or(score, |best: f64| best.max(score)));
    for name in &keys.fuzzy {
        match name.folded.find(&term.folded) {
            Some(0) => take(FUZZY_PREFIX),
            Some(_) => take(FUZZY_SUBSTRING),
            None => {
                if let Some(score) = subsequence_score(term, name) {
                    take(FUZZY_SUBSEQUENCE + score);
                }
            }
        }
    }
    for text in &keys.substring {
        if text.contains(&term.folded) {
            take(SUBSTRING);
        }
    }
    best
}

/// A search index over one list, in display order.
#[derive(Debug, Clone)]
pub struct TextSearchIndex {
    keys: Vec<PreparedKeys>,
}

impl TextSearchIndex {
    pub fn new(items: impl IntoIterator<Item = SearchKeys>) -> Self {
        let keys = items
            .into_iter()
            .map(|keys| PreparedKeys {
                fuzzy: keys
                    .fuzzy
                    .iter()
                    .filter(|value| !value.is_empty())
                    .map(|value| {
                        let stripped = strip(value);
                        PreparedName { folded: stripped.to_lowercase(), chars: stripped.chars().collect() }
                    })
                    .collect(),
                substring: keys.substring.iter().filter(|value| !value.is_empty()).map(|value| fold(value)).collect(),
            })
            .collect();
        Self { keys }
    }

    /// Indices of the matching items, best total score first, build order on
    /// ties; every index when the query is blank.
    pub fn search(&self, query: &str) -> Vec<usize> {
        let terms: Vec<Term> = query
            .split_whitespace()
            .map(|term| {
                let stripped = strip(term);
                Term { folded: stripped.to_lowercase(), chars: stripped.chars().collect() }
            })
            .filter(|term| !term.folded.is_empty())
            .collect();
        if terms.is_empty() {
            return (0..self.keys.len()).collect();
        }
        let mut ranked: Vec<(usize, f64)> = Vec::new();
        'items: for (index, keys) in self.keys.iter().enumerate() {
            let mut score = 0.0;
            for term in &terms {
                match term_score(term, keys) {
                    Some(hit) => score += hit,
                    None => continue 'items,
                }
            }
            ranked.push((index, score));
        }
        // Stable: equal scores keep build order.
        ranked.sort_by(|a, b| b.1.total_cmp(&a.1));
        ranked.into_iter().map(|(index, _)| index).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One row of the original's fixture: fuzzy keys `[id, title]`,
    /// substring key `[description]`.
    struct Row(&'static str, &'static str, &'static str);

    const ROWS: &[Row] = &[
        Row("compact", "Compact context", "Summarize earlier turns to free model context"),
        Row("clipboard-paste", "Clipboard paste", "Paste images and text into the composer"),
        Row("computer-use", "Computer use", "Control the mouse, keyboard, and screen"),
        Row("session-title", "Session title", "Generate a title for each session with a model"),
    ];

    fn ids(query: &str, rows: &[Row]) -> Vec<&'static str> {
        let index = TextSearchIndex::new(rows.iter().map(|Row(id, title, description)| SearchKeys {
            fuzzy: vec![(*id).into(), (*title).into()],
            substring: vec![(*description).into()],
        }));
        index.search(query).into_iter().map(|at| rows[at].0).collect()
    }

    fn only(ids_: &[&'static str]) -> Vec<Row> {
        ids_.iter().map(|id| Row(id, "", "")).collect()
    }

    // Recorded cases: packages/util/text-search/tests/text-search.spec.ts.
    #[test]
    fn blank_and_fuzzy_subsequences() {
        assert_eq!(ids("   ", ROWS), ["compact", "clipboard-paste", "computer-use", "session-title"]);
        let cpt = ids("cpt", ROWS);
        assert!(cpt.contains(&"compact") && cpt.contains(&"computer-use") && !cpt.contains(&"session-title"));
        assert!(ids("xyz", ROWS).is_empty());
    }

    #[test]
    fn tiers_rank_prefix_substring_subsequence_then_substring_keys() {
        let items = [Row("notes", "", "Keep model notes"), Row("mxoxdxexl", "", ""), Row("big-model", "", ""), Row("model-list", "", "")];
        assert_eq!(ids("model", &items), ["model-list", "big-model", "mxoxdxexl", "notes"]);
        // Word starts outrank letters scattered inside one word.
        assert_eq!(ids("ftr", &only(&["filter", "f-t-r-x"])), ["f-t-r-x", "filter"]);
        assert_eq!(ids("open", &only(&["open-z", "open-a", "x-open"])), ["open-z", "open-a", "x-open"]);
    }

    #[test]
    fn subsequences_start_at_word_starts() {
        let items = [
            Row("refactor", "Refactor build pipeline", ""),
            Row("flash", "DeepSeekFlash", ""),
            Row("zh", "插件筛选", ""),
        ];
        assert!(ids("fab", &items).is_empty());
        assert_eq!(ids("rbp", &items), ["refactor"]);
        assert_eq!(ids("sflsh", &items), ["flash"]);
        assert_eq!(ids("件选", &items), ["zh"]);
        assert_eq!(ids("bz", &only(&["foo-bar baz"])), ["foo-bar baz"]);
        assert_eq!(ids("plg", &only(&["Open plugin manager"])), ["Open plugin manager"]);
        assert_eq!(ids("cpt", &only(&["Script compact"])), ["Script compact"]);
        assert_eq!(ids("plgn mngr", &only(&["Open plugin manager", "Open plugin list"])), ["Open plugin manager"]);
        assert_eq!(ids("plgn plg", &only(&["Open plugin manager"])), ["Open plugin manager"]);
    }

    #[test]
    fn substring_keys_match_contiguously_and_every_term_must_match() {
        let items = [
            Row("title-only", "", "session-3f2a9c1d-77aa-4b1e-9d0e-5a6b7c8d9e0f"),
            Row("other", "", "session-a1b2c3d4-0000-4000-8000-000000000000"),
        ];
        assert_eq!(ids("a1", &items), ["other"]);
        assert_eq!(ids("3f2a9c", &items), ["title-only"]);
        assert_eq!(ids("mouse", ROWS), ["computer-use"]);
        assert!(ids("invoice", ROWS).is_empty());
        assert_eq!(ids("paste composer", ROWS), ["clipboard-paste"]);
        assert!(ids("paste mouse", ROWS).is_empty());
    }

    #[test]
    fn case_width_diacritics_and_strokes_fold() {
        let items = [Row("ＷＥＢ-search", "", "Café résumé")];
        for query in ["web", "WEB", "cafe", "RESUME"] {
            assert_eq!(ids(query, &items), ["ＷＥＢ-search"], "{query}");
        }
        assert_eq!(ids("ｃｐｔ", &only(&["Compact"])), ["Compact"]);
        assert_eq!(ids("wb", &only(&["ＷＥＢ-search"])), ["ＷＥＢ-search"]);
        assert_eq!(ids("re\u{301}sm", &only(&["Résumé"])), ["Résumé"]);
        assert_eq!(ids("resm", &only(&["Résumé"])), ["Résumé"]);
        assert_eq!(ids("lodz", &only(&["Łódź"])), ["Łódź"]);
        assert_eq!(ids("ostf", &only(&["Østfold"])), ["Østfold"]);
        assert_eq!(ids("mlg", &only(&["Małgorzata"])), ["Małgorzata"]);
        assert!(ids("か", &only(&["が"])).is_empty());
    }

    #[test]
    fn combining_marks_and_astral_code_points() {
        assert_eq!(ids("\u{301}", &only(&["alpha", "beta"])), ["alpha", "beta"]);
        assert_eq!(ids("\u{301} beta", &only(&["alpha", "beta"])), ["beta"]);
        assert_eq!(ids("𠀀b", &only(&["中𠀀x-b"])), ["中𠀀x-b"]);
        assert!(ids("x𠀀", &only(&["a 𠀀"])).is_empty());
    }
}
