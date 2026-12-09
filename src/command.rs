//! `/craftorio_ui`: the way of WebAssembly server mods (they cannot link a native mod, but they can run its command,
//! task 1.7 of ui-core) and of operators. Only the console and operators of level 2 run it. The root is the mod id
//! of this copy of CUI (`crate::ids`): `/craftorio_ui` in the native mod, `/<host>` in a mod that builds the core in.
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

use crate::event::Change;
#[cfg(feature = "hud")]
use crate::hud::Hud;
use crate::server;
use crate::tree::{Label, Node};
#[cfg(feature = "demo")]
use mod_api::CommandSource;
use mod_api::{Command, CommandArgumentValue, Flow, RegisterCommandsEvent, RunModCommandEvent, ServerHost, Text};
use serde::Deserialize;

/// The usage lines of the command with the root `root`, by the features of this build.
pub(crate) fn usage(root: &str) -> Vec<String> {
    let mut lines = vec![
        format!("{root} open <players:players> <json:text>"),
        format!("{root} set <player:player> <token:integer> <node:word> <json:text>"),
        format!("{root} close <player:player> <token:integer>"),
    ];
    if cfg!(feature = "hud") {
        lines.push(format!("{root} hud <players:players> <json:text>"));
        lines.push(format!("{root} hud_remove <players:players> <owner:word> <id:word>"));
    }
    if cfg!(feature = "demo") {
        lines.push(format!("{root} demo [what:word]"));
    }
    lines
}

pub fn register(event: &mut RegisterCommandsEvent<'_>) {
    let Some(ids) = crate::ids::ids() else { return };
    event
        .commands
        .extend(usage(&ids.mod_id).iter().map(|line| Command::op(line, 2)));
}

#[derive(Deserialize)]
struct OpenArgs {
    owner: String,
    #[serde(default)]
    title: Option<Label>,
    root: Node,
}

#[cfg(feature = "hud")]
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
    let Some(root) = crate::ids::mod_id() else {
        return Flow::Continue;
    };
    let literals = &event.command.literals;
    if literals.first().map(String::as_str) != Some(root) {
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
                    say(host, format!("{root} open {p:032x}: {r:?}"));
                }
            }
            Err(e) => say(host, format!("{root} open: bad JSON: {e}")),
        },
        Some("set") => match (players.first(), token, serde_json::from_str::<Change>(&text(1))) {
            (Some(p), Some(t), Ok(change)) => {
                let r = server::set(host, *p, t, &text(0), change);
                say(host, format!("{root} set: {r:?}"));
            }
            (_, _, Err(e)) => say(host, format!("{root} set: bad JSON: {e}")),
            _ => say(host, format!("{root} set: no player or token")),
        },
        Some("close") => {
            if let (Some(p), Some(t)) = (players.first(), token) {
                let r = server::close(host, *p, t);
                say(host, format!("{root} close: {r:?}"));
            }
        }
        #[cfg(feature = "hud")]
        Some("hud") => match serde_json::from_str::<HudArgs>(&text(0)) {
            Ok(args) => {
                for p in players {
                    let r = server::hud(host, p, &args.owner, &args.id, args.hud.clone());
                    say(host, format!("{root} hud {p:032x}: {r:?}"));
                }
            }
            Err(e) => say(host, format!("{root} hud: bad JSON: {e}")),
        },
        #[cfg(feature = "hud")]
        Some("hud_remove") => {
            for p in players {
                let _ = server::hud_remove(host, p, &text(0), &text(1));
            }
        }
        #[cfg(feature = "demo")]
        Some("demo") => match event.source {
            CommandSource::Player { player, .. } => {
                let p = player.uuid();
                let r = match texts.first().map(String::as_str) {
                    Some("chest") => crate::demo::chest(host, p),
                    Some("pause") => crate::demo::pause(host, p),
                    Some("body") => crate::demo_body::open(host, p),
                    _ => crate::demo::open(host, p),
                };
                say(host, format!("{root} demo: {r:?}"));
            }
            _ => say(host, format!("{root} demo: run it as a player")),
        },
        _ => return Flow::Continue,
    }
    event.cancelled = true;
    Flow::Cancel
}

#[cfg(test)]
mod tests {
    use crate::ids::Ids;

    /// The native mod's command is as before the core (the six lines of `register` then).
    #[cfg(feature = "demo")]
    #[test]
    fn native_usage_is_as_before() {
        assert_eq!(
            super::usage(&Ids::native().mod_id),
            [
                "craftorio_ui open <players:players> <json:text>",
                "craftorio_ui set <player:player> <token:integer> <node:word> <json:text>",
                "craftorio_ui close <player:player> <token:integer>",
                "craftorio_ui hud <players:players> <json:text>",
                "craftorio_ui hud_remove <players:players> <owner:word> <id:word>",
                "craftorio_ui demo [what:word]",
            ]
        );
    }

    #[test]
    fn a_host_has_its_own_root() {
        let lines = super::usage(&Ids::of("craftorio_idols").mod_id);
        assert!(lines.iter().all(|l| l.starts_with("craftorio_idols ")), "{lines:?}");
        let expected = 3 + 2 * usize::from(cfg!(feature = "hud")) + usize::from(cfg!(feature = "demo"));
        assert_eq!(lines.len(), expected);
    }
}
