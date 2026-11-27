//! `/craftorio_ui`: the way of WebAssembly server mods (they cannot link a native mod, but they can run its command,
//! task 1.7 of ui-core) and of operators. Only the console and operators of level 2 run it.
//!
//! - `/craftorio_ui open <players> <json>`: `{"owner": "mymod", "title": {...}, "root": {...}}`. Each widget with a
//!   `command` runs it when the player uses it, as the console, with `{player}`, `{token}` and `{value}` put in.
//! - `/craftorio_ui set <player> <token> <node> <json change>`, `/craftorio_ui close <player> <token>`.
//! - `/craftorio_ui hud <players> <json>`: `{"owner": "mymod", "id": "x", "hud": {...}}`;
//!   `/craftorio_ui hud_remove <players> <owner> <id>`.
//! - `/craftorio_ui demo [chest|pause|body]`: the demo screen, a chest with buttons, a pause menu button, or a
//!   container screen of a mod's menu type, on the player who runs it.
//!
//! The feedback names the tokens: `run_command_with_output` gives them back to the caller.

use crate::event::{Change, Event};
use crate::hud::Hud;
use crate::server;
use crate::tree::{Label, Node};
use mod_api::{
    Command, CommandArgumentValue, CommandSource, Flow, RegisterCommandsEvent, RunModCommandEvent, ServerHost, Text,
};
use serde::Deserialize;

pub fn register(event: &mut RegisterCommandsEvent<'_>) {
    event.commands.extend([
        Command::op("craftorio_ui open <players:players> <json:text>", 2),
        Command::op(
            "craftorio_ui set <player:player> <token:integer> <node:word> <json:text>",
            2,
        ),
        Command::op("craftorio_ui close <player:player> <token:integer>", 2),
        Command::op("craftorio_ui hud <players:players> <json:text>", 2),
        Command::op("craftorio_ui hud_remove <players:players> <owner:word> <id:word>", 2),
        Command::op("craftorio_ui demo [what:word]", 2),
    ]);
}

#[derive(Deserialize)]
struct OpenArgs {
    owner: String,
    #[serde(default)]
    title: Option<Label>,
    root: Node,
}

#[derive(Deserialize)]
struct HudArgs {
    owner: String,
    id: String,
    hud: Hud,
}

fn say(host: &mut dyn ServerHost, line: String) {
    let _ = host.commands().feedback(Text::literal(line));
}

pub fn run(host: &mut dyn ServerHost, event: &mut RunModCommandEvent<'_>) -> Flow {
    let literals = &event.command.literals;
    if literals.first().map(String::as_str) != Some("craftorio_ui") {
        return Flow::Continue;
    }
    let mut players = Vec::new();
    let mut texts = Vec::new();
    let mut token = None;
    for a in &event.command.arguments {
        match &a.value {
            CommandArgumentValue::Players(list) => players.extend(list.iter().map(|p| p.uuid())),
            CommandArgumentValue::Player(p) => players.push(p.uuid()),
            CommandArgumentValue::String(s) => texts.push(s.clone()),
            CommandArgumentValue::Integer(n) => token = u32::try_from(*n).ok(),
            _ => {}
        }
    }
    let text = |i: usize| texts.get(i).cloned().unwrap_or_default();
    match literals.get(1).map(String::as_str) {
        Some("open") => match serde_json::from_str::<OpenArgs>(&text(0)) {
            Ok(args) => {
                for p in players {
                    let r = server::open(host, p, &args.owner, args.title.clone(), args.root.clone(), None);
                    say(host, format!("craftorio_ui open {p:032x}: {r:?}"));
                }
            }
            Err(e) => say(host, format!("craftorio_ui open: bad JSON: {e}")),
        },
        Some("set") => match (players.first(), token, serde_json::from_str::<Change>(&text(1))) {
            (Some(p), Some(t), Ok(change)) => {
                let r = server::set(host, *p, t, &text(0), change);
                say(host, format!("craftorio_ui set: {r:?}"));
            }
            (_, _, Err(e)) => say(host, format!("craftorio_ui set: bad JSON: {e}")),
            _ => say(host, "craftorio_ui set: no player or token".into()),
        },
        Some("close") => {
            if let (Some(p), Some(t)) = (players.first(), token) {
                let r = server::close(host, *p, t);
                say(host, format!("craftorio_ui close: {r:?}"));
            }
        }
        Some("hud") => match serde_json::from_str::<HudArgs>(&text(0)) {
            Ok(args) => {
                for p in players {
                    let r = server::hud(host, p, &args.owner, &args.id, args.hud.clone());
                    say(host, format!("craftorio_ui hud {p:032x}: {r:?}"));
                }
            }
            Err(e) => say(host, format!("craftorio_ui hud: bad JSON: {e}")),
        },
        Some("hud_remove") => {
            for p in players {
                let _ = server::hud_remove(host, p, &text(0), &text(1));
            }
        }
        Some("demo") => match event.source {
            CommandSource::Player { player, .. } => {
                let p = player.uuid();
                let r = match texts.first().map(String::as_str) {
                    Some("chest") => crate::demo::chest(host, p),
                    Some("pause") => crate::demo::pause(host, p),
                    Some("body") => crate::demo_body::open(host, p),
                    _ => crate::demo::open(host, p),
                };
                say(host, format!("craftorio_ui demo: {r:?}"));
            }
            _ => say(host, "craftorio_ui demo: run it as a player".into()),
        },
        _ => return Flow::Continue,
    }
    event.cancelled = true;
    Flow::Cancel
}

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
