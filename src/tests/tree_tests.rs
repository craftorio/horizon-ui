use crate::event::{Action, Change, Event, Value, apply, valid};
#[cfg(feature = "hud")]
use crate::hud::Hud;
use crate::text::{Lang, fill as fill_pattern, resolve};
use crate::tree::{BarColor, Group, Kind, Label, Node, TreeError, check, from_json, to_json};
use crate::view::Place;
use crate::widget_command::{fill, quote, uuid};
use crate::wire::{Target, ToClient, ToServer, pack, unpack};

fn button(id: &str) -> Node {
    Node::new(Kind::Button {
        label: Label::text(id),
        style: Default::default(),
    })
    .id(id)
}

fn column(children: Vec<Node>) -> Node {
    Node::new(Kind::Column(Group {
        children,
        ..Default::default()
    }))
}

#[test]
fn json_goes_there_and_back() {
    // the demo has every widget; a build without it has a small tree
    #[cfg(feature = "demo")]
    let root = crate::demo::tree();
    #[cfg(not(feature = "demo"))]
    let root = column(vec![button("a"), column(vec![button("b")])]);
    let json = to_json(&root);
    assert_eq!(from_json(&json).unwrap(), root);
}

#[test]
fn json_of_a_hand_written_tree() {
    let json = r#"{"version": 1, "root": {"type": "column", "gap": 4, "children": [
        {"type": "label", "text": {"key": "mymod.hello", "args": [{"text": "Steve"}]}},
        {"type": "button", "id": "ok", "label": {"text": "OK"}, "width": {"fixed": 200}, "command": "mymod ok {player}"},
        {"type": "slider", "id": "v", "label": {"text": "V"}, "min": 0, "max": 10, "value": 5}
    ]}}"#;
    let root = from_json(json).unwrap();
    assert_eq!(root.flatten().len(), 4);
    assert_eq!(root.find("ok").unwrap().command.as_deref(), Some("mymod ok {player}"));
}

#[test]
fn bad_trees_are_refused() {
    assert_eq!(
        check(&column(vec![button("a"), button("a")])),
        Err(TreeError::DuplicateId("a".into()))
    );
    let no_id = Node::new(Kind::Checkbox {
        label: Label::text("x"),
        checked: false,
    });
    assert_eq!(check(&column(vec![no_id])), Err(TreeError::MissingId(1)));
    let slider = Node::new(Kind::Slider {
        label: Label::text("s"),
        min: 5.0,
        max: 1.0,
        step: 0.0,
        value: 2.0,
    })
    .id("s");
    assert!(matches!(check(&slider), Err(TreeError::Invalid { .. })));
    assert!(matches!(
        from_json(r#"{"version": 2, "root": {"type": "spacer"}}"#),
        Err(TreeError::Version(2))
    ));
    let mut deep = Node::new(Kind::Spacer);
    for _ in 0..40 {
        deep = column(vec![deep]);
    }
    assert_eq!(check(&deep), Err(TreeError::TooDeep));
}

#[test]
fn the_server_checks_events() {
    let slider = Node::new(Kind::Slider {
        label: Label::text("s"),
        min: 0.0,
        max: 10.0,
        step: 1.0,
        value: 2.0,
    })
    .id("s");
    let field = Node::new(Kind::TextField {
        value: String::new(),
        max_length: 4,
        hint: None,
    })
    .id("t");
    let root = column(vec![button("b"), button("off").active(false), slider, field]);
    let ev = |node: &str, action, value| Event {
        node: node.into(),
        action,
        value,
    };
    assert!(valid(&root, &ev("b", Action::Pressed, None)));
    assert!(!valid(&root, &ev("off", Action::Pressed, None)), "an inactive button");
    assert!(!valid(&root, &ev("nope", Action::Pressed, None)), "no such widget");
    assert!(valid(&root, &ev("s", Action::Changed, Some(Value::Number(10.0)))));
    assert!(
        !valid(&root, &ev("s", Action::Changed, Some(Value::Number(99.0)))),
        "out of range"
    );
    assert!(
        !valid(&root, &ev("s", Action::Changed, Some(Value::Bool(true)))),
        "a value of another kind"
    );
    assert!(valid(
        &root,
        &ev("t", Action::Submitted, Some(Value::Text("abcd".into())))
    ));
    assert!(
        !valid(&root, &ev("t", Action::Changed, Some(Value::Text("abcde".into())))),
        "too long"
    );
}

#[test]
fn changes_apply() {
    let mut root = column(vec![
        Node::new(Kind::Label {
            text: Label::text("a"),
            color: 0,
            shadow: false,
            scale: 1.0,
        })
        .id("l"),
        Node::new(Kind::Progress {
            value: 0.0,
            label: None,
            color: BarColor::Red,
        })
        .id("p"),
    ]);
    assert!(apply(&mut root, "l", &Change::Text(Label::text("b"))));
    assert!(apply(&mut root, "p", &Change::Value(Value::Number(2.0))));
    assert!(!apply(&mut root, "l", &Change::Value(Value::Bool(true))));
    assert!(matches!(&root.find("p").unwrap().kind, Kind::Progress { value, .. } if *value == 1.0));
}

struct Table;
impl Lang for Table {
    fn translate(&self, key: &str) -> Option<String> {
        match key {
            "body" => Some("Body of %s".into()),
            "two" => Some("%2$s, then %1$s, 100%%".into()),
            _ => None,
        }
    }
}

#[test]
fn labels_are_translated() {
    assert_eq!(
        resolve(&Table, &Label::key_with("body", vec![Label::text("Steve")])),
        "Body of Steve"
    );
    assert_eq!(
        fill_pattern("%2$s, then %1$s, 100%%", &["a".into(), "b".into()]),
        "b, then a, 100%"
    );
    assert_eq!(resolve(&Table, &Label::key("missing.key")), "missing.key");
}

#[test]
fn widget_commands_cannot_add_words() {
    assert_eq!(quote("Steve_1"), "Steve_1");
    assert_eq!(quote("a b\" ; /op me"), "\"a b\\\" ; /op me\"");
    assert_eq!(
        uuid(0x0123456789abcdef0123456789abcdef),
        "01234567-89ab-cdef-0123-456789abcdef"
    );
    let event = Event {
        node: "n".into(),
        action: Action::Changed,
        value: Some(Value::Text("x y".into())),
    };
    assert_eq!(
        fill("gp trust {player} {value} {token}", 1, 7, &event),
        "gp trust 00000000-0000-0000-0000-000000000001 \"x y\" 7"
    );
}

#[test]
fn messages_go_there_and_back() {
    let open = ToClient::Attach {
        token: 3,
        owner: "knockout".into(),
        target: Target::menu("knockout:body"),
        place: Place::BELOW,
        room: 0.0,
        stay: false,
        root: button("take_all"),
    };
    assert_eq!(unpack::<ToClient>(&pack(&open).unwrap()).unwrap(), open);
    #[cfg(feature = "hud")]
    {
        let hud = ToClient::Hud {
            owner: "knockout".into(),
            id: "rescue".into(),
            hud: Hud::progress(Label::text("Rescuing"), 0.25, 0.05, BarColor::Green, 40),
        };
        assert_eq!(unpack::<ToClient>(&pack(&hud).unwrap()).unwrap(), hud);
    }
    let action = ToServer::Action {
        token: 3,
        event: Event {
            node: "take_all".into(),
            action: Action::Pressed,
            value: None,
        },
    };
    assert_eq!(unpack::<ToServer>(&pack(&action).unwrap()).unwrap(), action);
}

#[test]
fn targets_match_screens() {
    assert!(Target::menu("knockout:body").matches("inventory", Some("knockout:body")));
    assert!(!Target::menu("knockout:body").matches("inventory", Some("minecraft:generic_9x3")));
    assert!(Target::screen("paused").matches("paused", None));
    assert!(!Target::screen("paused").matches("inventory", None));
}

#[test]
fn a_big_packet_passes_the_codec() {
    let packet = crate::wire::Packet {
        json: "x".repeat(20_000),
    };
    let bytes = mod_api::encode_payload(&packet, crate::wire::MAX_BYTES + 64).unwrap();
    assert_eq!(mod_api::decode_payload::<crate::wire::Packet>(&bytes).unwrap(), packet);
    let too_big = crate::wire::Packet {
        json: "x".repeat(crate::wire::MAX_BYTES + 1),
    };
    assert!(mod_api::encode_payload(&too_big, crate::wire::MAX_BYTES * 2).is_err());
}

#[test]
fn a_menu_layout_puts_its_slots_in_order() {
    use crate::menu::{MenuLayout, SlotGrid};
    let layout = MenuLayout {
        width: 200.0,
        height: 240.0,
        grids: vec![
            SlotGrid {
                at: [8.0, 30.0],
                columns: 1,
                count: 4,
            },
            SlotGrid {
                at: [30.0, 30.0],
                columns: 9,
                count: 49,
            },
        ],
        inventory: [20.0, 158.0],
    };
    let screen = layout.screen();
    assert_eq!(screen.slots.len(), 53);
    assert_eq!(screen.slots[3], Some([8.0, 84.0]));
    assert_eq!(screen.slots[4], Some([30.0, 30.0]));
    assert_eq!(screen.slots[13], Some([30.0, 48.0]), "the second row of the grid");
    assert!(screen.own_background && screen.own_labels);
}
