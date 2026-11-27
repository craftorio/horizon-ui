//! `/craftorio_ui demo body`: a container screen of a mod's own menu type (`craftorio_ui:demo`, 53 slots), as
//! Knockout's body screen is made: four armour slots apart, a grid of items, texts and buttons in the panel, and the
//! player's inventory below. It is the example and the check of the way (`crate::menu`, `server::attach`).

use crate::event::Event;
use crate::menu::{MenuLayout, SlotGrid};
use crate::server::{self, UiError};
use crate::tree::{Align, Group, Kind, Label, Node, Size, Style};
use crate::view::Place;
use crate::wire::Target;
use mod_api::{ClientHost, Identifier, ItemStack, MenuReplace, MenuScreenEvent, Screen, ServerHost, Text};
use std::sync::Arc;

/// The menu type, declared in `data/craftorio_ui/horizon/menu/demo.json`.
pub const MENU: &str = "craftorio_ui:demo";

/// The screen: the armour column at the left, 7 rows of 7 items right of it, the buttons under them, the inventory
/// (its label 12 pixels above its first row, as vanilla's).
pub fn layout() -> MenuLayout {
    MenuLayout {
        width: 176.0,
        height: 282.0,
        grids: vec![
            SlotGrid {
                at: [8.0, 32.0],
                columns: 1,
                count: 4,
            },
            SlotGrid {
                at: [44.0, 32.0],
                columns: 7,
                count: 49,
            },
        ],
        inventory: [8.0, 200.0],
    }
}

/// The `menu_screen` of the menu type.
pub struct DemoMenu;

#[mod_api::horizon_part]
impl mod_api::MenuPart for DemoMenu {
    fn menu_screen(&self, _host: &dyn ClientHost, _event: &mut MenuScreenEvent<'_>) -> Option<Screen> {
        Some(layout().screen())
    }
}

fn key(k: &str) -> Label {
    Label::key(&format!("craftorio_ui.demo.{k}"))
}

/// The texts and the buttons, on the panel.
pub fn tree(name: &str) -> Node {
    let dark = |text: Label, id: &str| {
        Node::new(Kind::Label {
            text,
            color: crate::draw::PANEL_TEXT,
            shadow: false,
            scale: 1.0,
        })
        .id(id)
    };
    let button = |id: &str| {
        Node::new(Kind::Button {
            label: key(id),
            style: Style::Normal,
        })
        .id(id)
        .width(Size::Fill(1.0))
    };
    let buttons = Node::new(Kind::Row(Group {
        children: vec![button("take_all"), button("take_armour")],
        gap: 4.0,
        ..Default::default()
    }))
    .width(Size::Fixed(160.0));
    let column = vec![
        dark(
            Label::key_with("craftorio_ui.demo.body_title", vec![Label::text(name)]),
            "title",
        ),
        dark(
            Label::key_with("craftorio_ui.demo.body_info", vec![Label::text("3"), Label::text("57")]),
            "info",
        ),
        Node::new(Kind::Spacer).height(Size::Fixed(132.0)),
        buttons,
        dark(Label::key("container.inventory"), "inventory"),
    ];
    Node::new(Kind::Column(Group {
        children: column,
        gap: 3.0,
        padding: 0.0,
        align: Align::Start,
    }))
}

/// Opens the demo body screen for `player`, with some items, or a chest menu for a client without the mod.
pub fn open(host: &mut dyn ServerHost, player: u128) -> Result<u32, UiError> {
    let handle = host.player(player).ok_or(UiError::NoPlayer)?;
    let menu = host
        .menu_keys()
        .into_iter()
        .find(|k| k.id(&*host) == MENU)
        .ok_or(UiError::NoScreen)?;
    let title = Text::translate("craftorio_ui.demo.chest", Vec::new());
    let window = handle
        .open_mod_menu(host, menu, title, Vec::new(), None, MenuReplace::CloseFirst)
        .map_err(|e| UiError::Send(format!("{e:?}")))?
        .ok_or(UiError::NoScreen)?;
    let item = |id: &str| {
        Identifier::parse(id)
            .ok()
            .and_then(|id| host.item_key(&id))
            .map(ItemStack::of)
    };
    let mut items: Vec<Option<ItemStack>> = vec![None; 53];
    for (i, id) in [
        "minecraft:iron_helmet",
        "minecraft:iron_chestplate",
        "minecraft:iron_leggings",
        "minecraft:iron_boots",
    ]
    .iter()
    .enumerate()
    {
        items[i] = item(id);
    }
    for (i, id) in [
        "minecraft:bread",
        "minecraft:torch",
        "minecraft:iron_pickaxe",
        "minecraft:oak_log",
        "minecraft:diamond",
    ]
    .iter()
    .enumerate()
    {
        items[4 + i * 3] = item(id);
    }
    host.menu_set_items(player, window, items)
        .map_err(|e| UiError::Send(format!("{e:?}")))?;
    let name = handle.name(&*host).unwrap_or_default();
    let handler: server::Handler = Arc::new(|host: &mut dyn ServerHost, player: u128, event: &Event| {
        let hud = crate::hud::Hud::lines(
            vec![(Label::text(&format!("{} {:?}", event.node, event.action)), 0xFFFF_FF55)],
            60,
        );
        let _ = server::hud(host, player, "craftorio_ui", "demo_line", hud);
    });
    let place = Place::inside(8.0, 6.0);
    server::attach(
        host,
        player,
        "craftorio_ui",
        Some(window),
        Target::menu(MENU),
        place,
        0.0,
        tree(&name),
        Some(handler),
    )
}
