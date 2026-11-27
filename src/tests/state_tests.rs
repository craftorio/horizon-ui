use super::Mono;
use crate::event::{Action, Value};
use crate::state::{State, slider_value};
use crate::tree::{Align, Group, Kind, Label, Node, Size};

fn tree() -> Node {
    let rows = (0..20)
        .map(|i| {
            Node::new(Kind::Label {
                text: Label::text(&format!("{i}")),
                color: 0,
                shadow: false,
                scale: 1.0,
            })
        })
        .collect();
    let list = Node::new(Kind::Column(Group {
        children: rows,
        gap: 1.0,
        padding: 0.0,
        align: Align::Start,
    }));
    Node::new(Kind::Column(Group {
        children: vec![
            Node::new(Kind::Button {
                label: Label::text("ok"),
                style: Default::default(),
            })
            .id("ok")
            .width(Size::Fixed(100.0)),
            Node::new(Kind::Checkbox {
                label: Label::text("c"),
                checked: false,
            })
            .id("check"),
            Node::new(Kind::Slider {
                label: Label::text("s"),
                min: 0.0,
                max: 10.0,
                step: 1.0,
                value: 0.0,
            })
            .id("s"),
            Node::new(Kind::Cycle {
                label: Label::text("m"),
                options: vec![Label::text("a"), Label::text("b")],
                index: 0,
            })
            .id("m"),
            Node::new(Kind::Button {
                label: Label::text("off"),
                style: Default::default(),
            })
            .id("off")
            .active(false),
            Node::new(Kind::Scroll { child: Box::new(list) })
                .width(Size::Fixed(60.0))
                .height(Size::Fixed(40.0)),
        ],
        gap: 0.0,
        padding: 0.0,
        align: Align::Start,
    }))
}

fn state() -> State {
    let mut s = State::new(tree());
    s.relayout([0.0, 0.0, 150.0, 140.0], &Mono);
    s
}

#[test]
fn tab_goes_round_the_active_widgets() {
    let mut s = state();
    let ids = |s: &State| s.nodes()[s.focus.unwrap()].id.clone().unwrap();
    s.key("key.keyboard.tab", 0);
    assert_eq!(ids(&s), "ok");
    for want in ["check", "s", "m", "ok"] {
        s.key("key.keyboard.tab", 0);
        assert_eq!(ids(&s), want, "the inactive button is skipped");
    }
    s.key("key.keyboard.tab", 1);
    assert_eq!(ids(&s), "m", "Shift+Tab goes back");
}

#[test]
fn a_press_uses_the_widget_under_the_mouse() {
    let mut s = state();
    let input = s.press([10.0, 10.0], 0);
    assert!(input.handled && input.click);
    assert_eq!(input.events[0].node, "ok");
    assert_eq!(input.events[0].action, Action::Pressed);
    let input = s.press([5.0, 30.0], 0);
    assert_eq!(input.events[0].value, Some(Value::Bool(true)), "the checkbox turns on");
    assert!(!s.press([5.0, 85.0], 0).handled, "the inactive button takes nothing");
    let input = s.press([5.0, 65.0], 1);
    assert_eq!(
        input.events[0].value,
        Some(Value::Number(1.0)),
        "a right click turns a cycle button back"
    );
}

#[test]
fn enter_and_space_use_the_focused_widget() {
    let mut s = state();
    s.key("key.keyboard.tab", 0);
    let input = s.key("key.keyboard.enter", 0);
    assert_eq!(input.events[0].node, "ok");
    s.key("key.keyboard.tab", 0);
    let input = s.key("key.keyboard.space", 0);
    assert_eq!(input.events[0].value, Some(Value::Bool(true)));
}

#[test]
fn a_slider_follows_the_mouse_and_the_arrows() {
    let mut s = state();
    // the slider is at y 40, 150 wide: its track runs from 4 to 146
    let input = s.press([75.0, 45.0], 0);
    assert_eq!(input.events[0].value, Some(Value::Number(5.0)));
    let input = s.dragged([146.0, 45.0]);
    assert_eq!(input.events[0].value, Some(Value::Number(10.0)));
    s.release();
    assert!(s.dragged([4.0, 45.0]).events.is_empty(), "no drag after the release");
    let input = s.key("key.keyboard.left", 0);
    assert_eq!(input.events[0].value, Some(Value::Number(9.0)));
    assert_eq!(slider_value(0.0, 1.0, 0.25, 0.3), 0.25);
}

#[test]
fn the_wheel_scrolls_and_the_rows_move() {
    let mut s = state();
    let area = s
        .nodes()
        .iter()
        .position(|n| matches!(n.kind, Kind::Scroll { .. }))
        .unwrap();
    let first_row = area + 2;
    let before = s.rect(first_row).unwrap()[1];
    assert!(s.wheel([10.0, 110.0], -1.0).handled);
    assert_eq!(s.scroll(area), crate::scroll::WHEEL_STEP);
    assert_eq!(s.rect(first_row).unwrap()[1], before - crate::scroll::WHEEL_STEP);
    s.wheel([10.0, 110.0], -100.0);
    assert_eq!(s.scroll(area), s.scroll_max(area), "not past the end");
    assert!(!s.wheel([10.0, 5.0], -1.0).handled, "the wheel over no scroll area");
}

#[test]
fn a_press_outside_clears_the_focus() {
    let mut s = state();
    s.key("key.keyboard.tab", 0);
    assert!(!s.press([140.0, 130.0], 0).handled);
    assert_eq!(s.focus, None);
}
