//! Labels as the player reads them: a translation key in the player's language, with its arguments put in.

use crate::layout::Measure;
use crate::tree::Label;
use mod_api::{ClientHost, DrawContext};

/// Something that knows the player's language: the game on the client, a table in tests.
pub trait Lang {
    fn translate(&self, key: &str) -> Option<String>;
}

impl Lang for &dyn ClientHost {
    fn translate(&self, key: &str) -> Option<String> {
        (**self).translate(key)
    }
}

/// The text of `label`: `%s` takes the next argument, `%1$s` the first; `%%` is `%`. A key with no text in the
/// player's language shows the key.
pub fn resolve(lang: &dyn Lang, label: &Label) -> String {
    match label {
        Label::Text { text } => text.clone(),
        Label::Key { key, args } => {
            let pattern = lang.translate(key).unwrap_or_else(|| key.clone());
            let args: Vec<String> = args.iter().map(|a| resolve(lang, a)).collect();
            fill(&pattern, &args)
        }
    }
}

/// Puts `args` into a Java format pattern, as vanilla's `TranslatableContents` does for `%s` and `%n$s`.
pub fn fill(pattern: &str, args: &[String]) -> String {
    let mut out = String::new();
    let mut next = 0;
    let mut chars = pattern.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '%' {
            out.push(c);
            continue;
        }
        match chars.peek().copied() {
            Some('%') => {
                chars.next();
                out.push('%');
            }
            Some('s') => {
                chars.next();
                out.push_str(args.get(next).map_or("", String::as_str));
                next += 1;
            }
            Some(d) if d.is_ascii_digit() => {
                let mut number = String::new();
                while let Some(d) = chars.peek().copied().filter(char::is_ascii_digit) {
                    number.push(d);
                    chars.next();
                }
                if chars.next() == Some('$') && chars.next() == Some('s') {
                    let n: usize = number.parse().unwrap_or(0);
                    out.push_str(args.get(n.saturating_sub(1)).map_or("", String::as_str));
                } else {
                    out.push('%');
                    out.push_str(&number);
                }
            }
            _ => out.push('%'),
        }
    }
    out
}

/// The layout's text width from the game's font, in the player's language.
pub struct GameMeasure<'a> {
    pub host: &'a dyn ClientHost,
    pub draw: &'a dyn DrawContext,
}

impl Measure for GameMeasure<'_> {
    fn width(&self, label: &Label) -> f32 {
        self.draw.text_width(&resolve(&self.host, label))
    }
}
