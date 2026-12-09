//! The core's own text keys (no `craftorio_ui.demo.*`), with their texts in en, ru and uk. A mod that builds the
//! core in copies them into its own lang files and tests that they are there (`core`). The keys keep the prefix
//! `craftorio_ui.`: two mods that give one key the same text do not conflict.
//!
//! The texts are here, not read from `assets/` with `include_str!`: the native build may compile `src/` without
//! `assets/` beside it. A test keeps them the same as `assets/craftorio_ui/lang/*.json`.

/// The languages, as the game names their lang files.
pub const LANGS: [&str; 3] = ["en_us", "ru_ru", "uk_ua"];

/// Each key with its texts in the order of `LANGS`.
const KEYS: [(&str, [&str; 3]); 6] = [
    ("craftorio_ui.checked", ["checked", "отмечено", "позначено"]),
    (
        "craftorio_ui.not_checked",
        ["not checked", "не отмечено", "не позначено"],
    ),
    ("craftorio_ui.back", ["Back", "Назад", "Назад"]),
    ("craftorio_ui.close", ["Close", "Закрыть", "Закрити"]),
    ("craftorio_ui.done", ["Done", "Готово", "Готово"]),
    ("craftorio_ui.cancel", ["Cancel", "Отмена", "Скасувати"]),
];

/// The core's keys and texts in one language (`en_us`, `ru_ru`, `uk_ua`), or None for another language.
pub fn core_in(lang: &str) -> Option<Vec<(&'static str, &'static str)>> {
    let i = LANGS.iter().position(|l| *l == lang)?;
    Some(KEYS.iter().map(|(key, texts)| (*key, texts[i])).collect())
}

/// The core's keys and texts: for each language of `LANGS`, its lang file's name and its lines.
pub fn core() -> Vec<(&'static str, Vec<(&'static str, &'static str)>)> {
    LANGS.iter().filter_map(|l| Some((*l, core_in(l)?))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    fn file(code: &str) -> BTreeMap<String, String> {
        let path = format!("{}/assets/craftorio_ui/lang/{code}.json", env!("CARGO_MANIFEST_DIR"));
        let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
        serde_json::from_str(&text).unwrap_or_else(|e| panic!("{path}: {e}"))
    }

    #[test]
    fn six_keys_in_each_language_as_in_the_files() {
        let all = core();
        assert_eq!(all.len(), 3);
        for (code, lines) in all {
            assert_eq!(lines.len(), 6, "{code}");
            let file = file(code);
            for (key, text) in &lines {
                assert!(!key.starts_with("craftorio_ui.demo."), "{key}");
                assert_eq!(file.get(*key).map(String::as_str), Some(*text), "{key} in {code}.json");
            }
            // every key of the file that is not a demo key is in the core
            let not_demo = file.keys().filter(|k| !k.starts_with("craftorio_ui.demo.")).count();
            assert_eq!(not_demo, lines.len(), "{code}.json");
        }
    }

    #[test]
    fn the_keys_of_the_view_are_in_the_core() {
        let view = include_str!("view.rs");
        let en = core_in("en_us").unwrap();
        for key in ["craftorio_ui.checked", "craftorio_ui.not_checked"] {
            assert!(view.contains(&format!("\"{key}\"")), "{key} is not in view.rs");
            assert!(en.iter().any(|(k, _)| *k == key), "{key}");
        }
    }
}
