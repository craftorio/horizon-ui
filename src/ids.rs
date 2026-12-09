//! The ids of CUI: its two payload channels, its mod screen, its HUD layer and its command root. The native mod
//! `craftorio_ui` uses `Ids::native()`; a mod that builds the core in gives its own mod id (`Ids::of`), because
//! Horizon accepts a registration only in the namespace of the mod that makes it.
//!
//! The ids also say which parts of CUI the mod uses: the command `/<mod id>` and the HUD layer. A host turns them on
//! with `with_commands` and `with_hud`; the native mod has both, and the demo. (These are not Cargo features:
//! Horizon refuses a native mod with Cargo features, `E_NATIVE_FEATURES`.)
//!
//! `hooks::register` sets the ids once. A second set with other ids is refused with a log line: one build has one
//! copy of CUI, with one set of ids.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};

/// The ids of one copy of CUI.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ids {
    /// The mod id: the mod screen's id and the command root.
    pub mod_id: String,
    /// The payload channel from the server.
    pub s2c: String,
    /// The payload channel from the client.
    pub c2s: String,
    /// The HUD layer.
    pub hud_layer: String,
    /// The command `/<mod_id>` (`open`, `set`, `close`, and `hud`, `hud_remove` with the HUD).
    pub commands: bool,
    /// The HUD layer and `server::hud`, `server::hud_remove`. Without it they give `UiError::NoHud`.
    pub hud: bool,
    /// `/craftorio_ui demo` and its menu: the native mod only, as its data is `craftorio_ui`'s.
    pub demo: bool,
}

impl Ids {
    /// The ids of the core in the mod `host`: `host`, `host:cui_s2c`, `host:cui_c2s`, `host:cui_hud`. No command,
    /// no HUD, no demo.
    pub fn of(host: &str) -> Ids {
        Ids {
            mod_id: host.into(),
            s2c: format!("{host}:cui_s2c"),
            c2s: format!("{host}:cui_c2s"),
            hud_layer: format!("{host}:cui_hud"),
            commands: false,
            hud: false,
            demo: false,
        }
    }

    /// With the command `/<mod id>`. The host also forwards `register_commands` and `run_mod_command`.
    pub fn with_commands(mut self) -> Ids {
        self.commands = true;
        self
    }

    /// With the HUD layer. The host also forwards `register_gui_layers` and `gui_layer_draw`.
    pub fn with_hud(mut self) -> Ids {
        self.hud = true;
        self
    }

    /// The ids of the native mod `craftorio_ui`, as they were before the core: they do not change.
    pub fn native() -> Ids {
        Ids {
            mod_id: "craftorio_ui".into(),
            s2c: "craftorio_ui:s2c".into(),
            c2s: "craftorio_ui:c2s".into(),
            hud_layer: "craftorio_ui:hud".into(),
            commands: true,
            hud: true,
            demo: cfg!(not(target_arch = "wasm32")),
        }
    }
}

static IDS: OnceLock<Ids> = OnceLock::new();
static WARNED: AtomicBool = AtomicBool::new(false);

/// Keeps `ids` in `cell` when it is empty. Gives the ids that the cell keeps, and whether they are `ids`.
pub(crate) fn set_in(cell: &OnceLock<Ids>, ids: Ids) -> (&Ids, bool) {
    let mut taken = false;
    let kept = cell.get_or_init(|| {
        taken = true;
        ids.clone()
    });
    if !taken && *kept != ids {
        eprintln!(
            "craftorio_ui: the ids {:?} are refused; this copy of CUI has the ids {:?}",
            ids.mod_id, kept.mod_id
        );
        return (kept, false);
    }
    (kept, true)
}

/// Sets the ids of this copy of CUI (`hooks::register`). Gives the ids that it keeps.
pub(crate) fn set(ids: Ids) -> &'static Ids {
    set_in(&IDS, ids).0
}

/// The ids, after `hooks::register`. Before it, None, and one log line: a call before `register` does nothing, it
/// does not use other ids.
pub fn ids() -> Option<&'static Ids> {
    let ids = IDS.get();
    if ids.is_none() && !WARNED.swap(true, Ordering::Relaxed) {
        eprintln!("craftorio_ui: CUI is used before hooks::register; the call does nothing");
    }
    ids
}

/// The mod id of this copy (the mod screen's id), after `hooks::register`.
pub(crate) fn mod_id() -> Option<&'static str> {
    ids().map(|i| i.mod_id.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_of_a_host() {
        let ids = Ids::of("craftorio_idols");
        assert_eq!(ids.mod_id, "craftorio_idols");
        assert_eq!(ids.s2c, "craftorio_idols:cui_s2c");
        assert_eq!(ids.c2s, "craftorio_idols:cui_c2s");
        assert_eq!(ids.hud_layer, "craftorio_idols:cui_hud");
        assert!(!ids.commands && !ids.hud && !ids.demo);
        let ids = ids.with_commands().with_hud();
        assert!(ids.commands && ids.hud && !ids.demo);
    }

    #[test]
    fn native_ids_are_as_before() {
        let ids = Ids::native();
        assert_eq!(ids.mod_id, "craftorio_ui");
        assert_eq!(ids.s2c, "craftorio_ui:s2c");
        assert_eq!(ids.c2s, "craftorio_ui:c2s");
        assert_eq!(ids.hud_layer, "craftorio_ui:hud");
        assert!(ids.commands && ids.hud && ids.demo);
    }

    #[test]
    fn a_second_set_is_kept_out() {
        let cell = OnceLock::new();
        let (first, ok) = set_in(&cell, Ids::of("craftorio_idols"));
        assert!(ok);
        assert_eq!(first.mod_id, "craftorio_idols");
        let (kept, ok) = set_in(&cell, Ids::native());
        assert!(!ok);
        assert_eq!(kept, &Ids::of("craftorio_idols"));
        // the same ids again are no conflict (a second `register` of the same host)
        assert!(set_in(&cell, Ids::of("craftorio_idols")).1);
    }
}
