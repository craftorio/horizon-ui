//! The demo screen (`/craftorio_ui demo`): every widget, opened by the server, with its events back on the server.
//! It shows that the parts work together, and it is the screen of the screenshots after each Horizon update.

use crate::event::{Action, Change, Event, Value};
use crate::hud::{Anchor, Hud};
use crate::server::{self, UiError};
use crate::tree::{Align, BarColor, Group, Kind, Label, Node, Size, Style};
use mod_api::ServerHost;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

const ITEMS: [&str; 12] = [
    "minecraft:stone",
    "minecraft:oak_log",
    "minecraft:iron_ingot",
    "minecraft:gold_ingot",
    "minecraft:diamond",
    "minecraft:emerald",
    "minecraft:apple",
    "minecraft:bread",
    "minecraft:bow",
    "minecraft:arrow",
    "minecraft:torch",
    "minecraft:chest",
];

fn key(k: &str) -> Label {
    Label::key(&format!("craftorio_ui.demo.{k}"))
}

fn group(children: Vec<Node>, gap: f32) -> Group {
    Group {
        children,
        gap,
        padding: 0.0,
        align: Align::Center,
    }
}

/// The demo tree.
pub fn tree() -> Node {
    let button = |id: &str, style| Node::new(Kind::Button { label: key(id), style }).id(id);
    let icons: Vec<Node> = (0..54)
        .map(|i| {
            let item = ITEMS[i % ITEMS.len()];
            Node::new(Kind::Icon {
                item: Some(item.into()),
                sprite: None,
            })
            .width(Size::Fixed(16.0))
            .height(Size::Fixed(16.0))
            .tooltip(vec![Label::text(item)])
        })
        .collect();
    let grid = Node::new(Kind::Grid {
        columns: 9,
        group: Group {
            children: icons,
            gap: 2.0,
            padding: 2.0,
            align: Align::Start,
        },
    });
    let rows = vec![
        Node::new(Kind::Row(group(
            vec![
                button("press", Style::Normal).width(Size::Fixed(98.0)),
                button("danger", Style::Danger).width(Size::Fixed(98.0)),
                button("inactive", Style::Normal).width(Size::Fixed(98.0)).active(false),
            ],
            4.0,
        ))),
        Node::new(Kind::Checkbox {
            label: key("check"),
            checked: false,
        })
        .id("check"),
        Node::new(Kind::Slider {
            label: key("volume"),
            min: 0.0,
            max: 100.0,
            step: 5.0,
            value: 50.0,
        })
        .id("volume")
        .width(Size::Fixed(302.0)),
        Node::new(Kind::Cycle {
            label: key("mode"),
            options: vec![key("fast"), key("slow"), key("off")],
            index: 0,
        })
        .id("mode")
        .width(Size::Fixed(302.0)),
        Node::new(Kind::TextField {
            value: String::new(),
            max_length: 32,
            hint: Some(key("name_hint")),
        })
        .id("name")
        .width(Size::Fixed(302.0)),
        Node::new(Kind::Label {
            text: key("nothing"),
            color: 0xFFFF_FF55,
            shadow: true,
            scale: 1.0,
        })
        .id("status"),
        Node::new(Kind::Progress {
            value: 0.5,
            label: Some(key("progress")),
            color: BarColor::Green,
        })
        .id("progress"),
        Node::new(Kind::Scroll { child: Box::new(grid) })
            .width(Size::Fixed(180.0))
            .height(Size::Fixed(56.0)),
        button("done", Style::Normal).width(Size::Fixed(200.0)),
    ];
    Node::new(Kind::Column(Group {
        children: rows,
        gap: 5.0,
        padding: 0.0,
        align: Align::Center,
    }))
}

/// Opens the demo on `player`'s client.
pub fn open(host: &mut dyn ServerHost, player: u128) -> Result<u32, UiError> {
    let token = Arc::new(AtomicU32::new(0));
    let t = token.clone();
    let handler: server::Handler = Arc::new(move |host: &mut dyn ServerHost, player: u128, event: &Event| {
        handle(host, player, t.load(Ordering::Relaxed), event);
    });
    let opened = server::open(host, player, "craftorio_ui", Some(key("title")), tree(), Some(handler))?;
    token.store(opened, Ordering::Relaxed);
    Ok(opened)
}

/// What the server does with the demo's events: it says each one in the status line.
fn handle(host: &mut dyn ServerHost, player: u128, token: u32, event: &Event) {
    let shown = match &event.value {
        Some(v) => format!("{} {:?}: {}", event.node, event.action, v.plain()),
        None => format!("{} {:?}", event.node, event.action),
    };
    let _ = server::set(host, player, token, "status", Change::Text(Label::text(&shown)));
    match (event.node.as_str(), &event.value) {
        ("volume", Some(Value::Number(n))) => {
            let _ = server::set(host, player, token, "progress", Change::Value(Value::Number(n / 100.0)));
        }
        ("check", Some(Value::Bool(b))) => {
            let _ = server::set(host, player, token, "danger", Change::Active(!b));
        }
        ("press", None) => {
            let hud = Hud::progress(key("hud_bar"), 0.0, 1.0 / 60.0, BarColor::Blue, 70).at(Anchor::Center);
            let _ = server::hud(host, player, "craftorio_ui", "demo", hud);
        }
        ("done", None) if event.action == Action::Pressed => {
            let _ = server::close(host, player, token);
        }
        _ => {}
    }
}

/// A line on `player`'s HUD for 3 seconds: what the demo's attachments say.
fn tell(host: &mut dyn ServerHost, player: u128, what: &str) {
    let hud = Hud::lines(vec![(Label::text(what), 0xFFFF_FF55)], 60);
    let _ = server::hud(host, player, "craftorio_ui", "demo_line", hud);
}

/// `/craftorio_ui demo chest`: a chest menu with two buttons under its window, as Knockout's body menu uses them.
pub fn chest(host: &mut dyn ServerHost, player: u128) -> Result<u32, UiError> {
    let stone = mod_api::Identifier::parse("minecraft:stone")
        .ok()
        .and_then(|id| host.item_key(&id));
    let items = (0..27)
        .map(|i| stone.filter(|_| i % 4 == 0).map(mod_api::ItemStack::of))
        .collect();
    let title = mod_api::Text::translate("craftorio_ui.demo.chest", Vec::new());
    let window = host
        .open_menu(player, 3, title, items, mod_api::MenuReplace::CloseFirst)
        .map_err(|e| UiError::Send(format!("{e:?}")))?
        .ok_or(UiError::NoScreen)?;
    let buttons = Node::new(Kind::Row(group(
        vec![
            Node::new(Kind::Button {
                label: key("take_all"),
                style: Style::Normal,
            })
            .id("take_all"),
            Node::new(Kind::Button {
                label: key("sort"),
                style: Style::Normal,
            })
            .id("sort"),
        ],
        4.0,
    )));
    let handler: server::Handler = Arc::new(|host: &mut dyn ServerHost, player: u128, event: &Event| {
        tell(host, player, &format!("{} {:?}", event.node, event.action));
    });
    let target = crate::wire::Target::menu("minecraft:generic_9x3");
    server::attach(
        host,
        player,
        "craftorio_ui",
        Some(window),
        target,
        crate::view::Place::BELOW,
        0.0,
        buttons,
        Some(handler),
    )
}

/// `/craftorio_ui demo pause`: a red button over "Back to Game" of the pause menu, until it is pressed.
pub fn pause(host: &mut dyn ServerHost, player: u128) -> Result<u32, UiError> {
    let button = Node::new(Kind::Button {
        label: key("pause_button"),
        style: Style::Danger,
    })
    .id("give_up")
    .width(Size::Fixed(204.0));
    let token = Arc::new(AtomicU32::new(0));
    let t = token.clone();
    let handler: server::Handler = Arc::new(move |host: &mut dyn ServerHost, player: u128, _: &Event| {
        tell(host, player, "pause button pressed");
        let _ = server::close(host, player, t.load(Ordering::Relaxed));
        // a screen asked for on the pause menu takes its place
        let _ = open(host, player);
    });
    let target = crate::wire::Target::screen("paused");
    let attached = server::attach(
        host,
        player,
        "craftorio_ui",
        None,
        target,
        crate::view::Place::PAUSE_TOP,
        0.0,
        button,
        Some(handler),
    )?;
    token.store(attached, Ordering::Relaxed);
    Ok(attached)
}
