//! Interface languages: English plus all the other 23 official EU languages and Brazilian
//! Portuguese (artcraftCloud's own interface has the same). `auto` follows the browser or the system.
//!
//! The English text is the key. Each other language is a `src/locales/<code>.tsv` file of
//! `English<TAB>translation` rows (`#` lines are comments); a text a language lacks shows in English.
//! The month and weekday names are rows too: `month.long.1`…`12`, `month.short.1`…`12`,
//! `day.long.1`…`7` and `day.short.1`…`7` (1 = Monday).

use chrono::Weekday;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;

/// `(code, name in that language, catalog)`; English (the source text) comes first and has no catalog.
pub static LANGUAGES: &[(&str, &str, &str)] = &[
    ("en", "English", ""),
    ("bg", "Български", include_str!("locales/bg.tsv")),
    ("cs", "Čeština", include_str!("locales/cs.tsv")),
    ("da", "Dansk", include_str!("locales/da.tsv")),
    ("de", "Deutsch", include_str!("locales/de.tsv")),
    ("el", "Ελληνικά", include_str!("locales/el.tsv")),
    ("es", "Español", include_str!("locales/es.tsv")),
    ("et", "Eesti", include_str!("locales/et.tsv")),
    ("fi", "Suomi", include_str!("locales/fi.tsv")),
    ("fr", "Français", include_str!("locales/fr.tsv")),
    ("ga", "Gaeilge", include_str!("locales/ga.tsv")),
    ("hr", "Hrvatski", include_str!("locales/hr.tsv")),
    ("hu", "Magyar", include_str!("locales/hu.tsv")),
    ("it", "Italiano", include_str!("locales/it.tsv")),
    ("lt", "Lietuvių", include_str!("locales/lt.tsv")),
    ("lv", "Latviešu", include_str!("locales/lv.tsv")),
    ("mt", "Malti", include_str!("locales/mt.tsv")),
    ("nl", "Nederlands", include_str!("locales/nl.tsv")),
    ("pl", "Polski", include_str!("locales/pl.tsv")),
    ("pt", "Português (Portugal)", include_str!("locales/pt.tsv")),
    ("pt-br", "Português (Brasil)", include_str!("locales/pt-br.tsv")),
    ("ro", "Română", include_str!("locales/ro.tsv")),
    ("sk", "Slovenčina", include_str!("locales/sk.tsv")),
    ("sl", "Slovenščina", include_str!("locales/sl.tsv")),
    ("sv", "Svenska", include_str!("locales/sv.tsv")),
];

thread_local! {
    static LANG: Cell<usize> = const { Cell::new(0) };
    static LOADED: RefCell<Loaded> = RefCell::new(Loaded::english());
}

type Table = HashMap<&'static str, &'static str>;

/// The current language's texts and date names.
struct Loaded {
    table: Table,
    months: [&'static str; 12],
    months_short: [&'static str; 12],
    days: [&'static str; 7],
    days_short: [&'static str; 7],
}

const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
const MONTHS_SHORT: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
const DAYS: [&str; 7] = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];
const DAYS_SHORT: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];

/// Parse one catalog: `English<TAB>translation` rows; `#` lines and blank lines are skipped.
fn parse(catalog: &'static str) -> Table {
    catalog
        .lines()
        .filter(|line| !line.trim().is_empty() && !line.starts_with('#'))
        .filter_map(|line| line.split_once('\t'))
        .filter(|(_, to)| !to.trim().is_empty())
        .collect()
}

impl Loaded {
    fn english() -> Self {
        Loaded { table: Table::new(), months: MONTHS, months_short: MONTHS_SHORT, days: DAYS, days_short: DAYS_SHORT }
    }

    fn of(catalog: &'static str) -> Self {
        let table = parse(catalog);
        let names = |prefix: &str, english: &[&'static str]| -> Vec<&'static str> {
            english.iter().enumerate().map(|(i, en)| table.get(format!("{prefix}.{}", i + 1).as_str()).copied().unwrap_or(en)).collect()
        };
        let months = names("month.long", &MONTHS);
        let months_short = names("month.short", &MONTHS_SHORT);
        let days = names("day.long", &DAYS);
        let days_short = names("day.short", &DAYS_SHORT);
        Loaded {
            months: months.try_into().unwrap_or(MONTHS),
            months_short: months_short.try_into().unwrap_or(MONTHS_SHORT),
            days: days.try_into().unwrap_or(DAYS),
            days_short: days_short.try_into().unwrap_or(DAYS_SHORT),
            table,
        }
    }
}

pub fn language_name(code: &str) -> &'static str {
    LANGUAGES.iter().find(|(c, _, _)| *c == code).map(|(_, n, _)| *n).unwrap_or("English")
}

/// The exact code, else the first language with the same base (`pt-ao` → `pt`, `de-at` → `de`).
fn index_of(code: &str) -> Option<usize> {
    let code = code.trim().to_ascii_lowercase().replace('_', "-");
    LANGUAGES.iter().position(|(c, _, _)| *c == code).or_else(|| {
        let base = code.split('-').next().unwrap_or("");
        LANGUAGES.iter().position(|(c, _, _)| c.split('-').next() == Some(base))
    })
}

fn system_language() -> String {
    #[cfg(target_arch = "wasm32")]
    {
        web_sys::window().and_then(|w| w.navigator().language()).unwrap_or_default()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::env::var("LC_ALL").or_else(|_| std::env::var("LANG")).unwrap_or_default().split('.').next().unwrap_or("").to_string()
    }
}

/// `auto` or a code; unknown codes fall back to English.
pub fn set_language(code: &str) {
    let idx = if code == "auto" || code.is_empty() { index_of(&system_language()) } else { index_of(code) }.unwrap_or(0);
    LANG.with(|l| l.set(idx));
    LOADED.with(|l| *l.borrow_mut() = if idx == 0 { Loaded::english() } else { Loaded::of(LANGUAGES[idx].2) });
}

pub fn current() -> &'static str {
    LANGUAGES[LANG.with(|l| l.get())].0
}

/// Translate an English interface text.
pub fn t(en: &'static str) -> &'static str {
    LOADED.with(|l| l.borrow().table.get(en).copied().unwrap_or(en))
}

pub fn month_name(m: u32) -> &'static str {
    LOADED.with(|l| l.borrow().months[(m.clamp(1, 12) - 1) as usize])
}
pub fn month_short(m: u32) -> &'static str {
    LOADED.with(|l| l.borrow().months_short[(m.clamp(1, 12) - 1) as usize])
}
pub fn weekday_name(d: Weekday) -> &'static str {
    LOADED.with(|l| l.borrow().days[d.num_days_from_monday() as usize])
}
pub fn weekday_short(d: Weekday) -> &'static str {
    LOADED.with(|l| l.borrow().days_short[d.num_days_from_monday() as usize])
}
pub fn weekday_letter(d: Weekday) -> String {
    weekday_short(d).chars().next().map(|c| c.to_uppercase().collect()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    fn placeholders(s: &str) -> Vec<String> {
        let mut v: Vec<String> = s.split('{').skip(1).filter_map(|p| p.split_once('}')).map(|(n, _)| n.to_string()).collect();
        v.sort();
        v
    }

    /// Every `t("…")` text in the sources.
    fn used_texts() -> BTreeSet<String> {
        fn walk(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
            for e in std::fs::read_dir(dir).unwrap().flatten() {
                let p = e.path();
                if p.is_dir() {
                    walk(&p, out);
                } else if p.extension().is_some_and(|x| x == "rs") {
                    out.push(p);
                }
            }
        }
        let mut files = Vec::new();
        walk(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut files);
        let mut out = BTreeSet::new();
        for f in files {
            if f.ends_with("i18n.rs") {
                continue;
            }
            let text = std::fs::read_to_string(&f).unwrap();
            let mut rest = text.as_str();
            while let Some(i) = rest.find("t(\"") {
                let before = rest[..i].chars().next_back();
                rest = &rest[i + 3..];
                if before.is_some_and(|c| c.is_alphanumeric() || c == '_') {
                    continue;
                }
                let mut end = 0;
                let b = rest.as_bytes();
                while end < b.len() && b[end] != b'"' {
                    end += if b[end] == b'\\' { 2 } else { 1 };
                }
                if rest[end..].starts_with("\")") {
                    out.insert(rest[..end].to_string());
                }
            }
        }
        out
    }

    #[test]
    fn every_language_has_every_text_with_its_placeholders() {
        let reference = parse(LANGUAGES.iter().find(|(c, _, _)| *c == "de").unwrap().2);
        assert!(reference.len() > 200, "found {} rows", reference.len());
        let used = used_texts();
        assert!(used.len() > 100, "found {} texts", used.len());
        for text in &used {
            assert!(reference.contains_key(text.as_str()), "no translation row for {text:?}");
        }
        for (code, _, catalog) in &LANGUAGES[1..] {
            let table = parse(catalog);
            let missing: Vec<&&str> = reference.keys().filter(|k| !table.contains_key(*k)).collect();
            assert!(missing.is_empty(), "{code} lacks {missing:?}");
            let extra: Vec<&&str> = table.keys().filter(|k| !reference.contains_key(*k)).collect();
            assert!(extra.is_empty(), "{code} has rows the others lack: {extra:?}");
            for (from, to) in &table {
                assert_eq!(placeholders(from), placeholders(to), "{code}: placeholders of {from:?}");
            }
            let mut rows: Vec<&str> = catalog.lines().filter(|l| !l.starts_with('#')).filter_map(|l| l.split_once('\t')).map(|(k, _)| k).collect();
            let n = rows.len();
            rows.sort();
            rows.dedup();
            assert_eq!(rows.len(), n, "{code} has a duplicate row");
        }
    }

    #[test]
    fn every_language_names_its_months_and_days() {
        for (code, _, _) in &LANGUAGES[1..] {
            set_language(code);
            for m in 1..=12 {
                assert_ne!(month_name(m), "", "{code} month {m}");
                assert_ne!(month_short(m), "", "{code} short month {m}");
            }
            assert_eq!(current(), *code);
            for d in 1..=7 {
                let day = Weekday::try_from(d - 1).unwrap();
                assert!(!weekday_name(day).is_empty() && !weekday_short(day).is_empty() && !weekday_letter(day).is_empty(), "{code} day {d}");
            }
            // None of them silently stayed English.
            assert_ne!(t("Today"), "Today", "{code}");
            assert_ne!(month_name(1), "January", "{code}");
        }
    }

    #[test]
    fn all_official_eu_languages_are_there() {
        for code in [
            "bg", "hr", "cs", "da", "nl", "en", "et", "fi", "fr", "de", "el", "hu", "ga", "it", "lv", "lt", "mt", "pl", "pt", "ro", "sk", "sl",
            "es", "sv", "pt-br",
        ] {
            assert!(LANGUAGES.iter().any(|(c, _, _)| *c == code), "{code} is missing");
        }
        let mut codes: Vec<&str> = LANGUAGES.iter().map(|l| l.0).collect();
        let n = codes.len();
        codes.sort();
        codes.dedup();
        assert_eq!(codes.len(), n, "no duplicates");
    }

    #[test]
    fn languages_switch_and_fall_back() {
        set_language("de");
        assert_eq!(t("Today"), "Heute");
        assert_eq!(month_name(3), "März");
        assert_eq!(t("not in the table"), "not in the table");
        set_language("pt-BR");
        assert_eq!(current(), "pt-br");
        set_language("pt-PT");
        assert_eq!(current(), "pt");
        set_language("pt");
        assert_eq!(current(), "pt");
        set_language("sv_SE");
        assert_eq!(current(), "sv");
        set_language("xx");
        assert_eq!(current(), "en");
        assert_eq!((t("Today"), month_name(1), weekday_short(Weekday::Mon)), ("Today", "January", "Mon"));
    }
}
