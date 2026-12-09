//! The command of a widget (`Node::command`): the server runs it as the console when the player uses the widget,
//! with `{player}`, `{token}` and `{value}` put in. It is part of every build, with or without the feature
//! `commands` (which is only the command `/<mod id>` of CUI itself).

use crate::event::Event;

/// A UUID as commands take it: `8-4-4-4-12` hex digits.
pub fn uuid(player: u128) -> String {
    let h = format!("{player:032x}");
    format!(
        "{}-{}-{}-{}-{}",
        &h[0..8],
        &h[8..12],
        &h[12..16],
        &h[16..20],
        &h[20..32]
    )
}

/// A value as one command argument: plain when it is only letters, digits, `_`, `-`, `.` and `+`; else in double
/// quotes with `\` and `"` escaped, so it cannot add words to the command.
pub fn quote(value: &str) -> String {
    let plain = !value.is_empty() && value.chars().all(|c| c.is_ascii_alphanumeric() || "_-.+".contains(c));
    if plain {
        return value.into();
    }
    let mut out = String::from("\"");
    for c in value.chars().filter(|c| !c.is_control()) {
        if c == '"' || c == '\\' {
            out.push('\\');
        }
        out.push(c);
    }
    out.push('"');
    out
}

/// A widget's command with `{player}`, `{token}` and `{value}` put in.
pub fn fill(line: &str, player: u128, token: u32, event: &Event) -> String {
    let value = event
        .value
        .as_ref()
        .map(|v| quote(&v.plain()))
        .unwrap_or_else(|| quote(""));
    line.replace("{player}", &uuid(player))
        .replace("{token}", &token.to_string())
        .replace("{value}", &value)
}
