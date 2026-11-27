use super::Mono;
use crate::layout::{layout, natural};
use crate::tree::{Align, Group, Kind, Label, Node, Size};
use crate::view::Place;

fn label(text: &str) -> Node {
    Node::new(Kind::Label {
        text: Label::text(text),
        color: 0,
        shadow: false,
        scale: 1.0,
    })
}

fn button(id: &str) -> Node {
    Node::new(Kind::Button {
        label: Label::text(id),
        style: Default::default(),
    })
    .id(id)
}

fn group(children: Vec<Node>, gap: f32) -> Group {
    Group {
        children,
        gap,
        padding: 0.0,
        align: Align::Start,
    }
}

#[test]
fn a_column_stacks_its_children() {
    let root = Node::new(Kind::Column(group(vec![label("abc"), button("ok")], 4.0)));
    assert_eq!(natural(&root, &Mono), [40.0, 9.0 + 4.0 + 20.0]);
    let l = layout(&root, [10.0, 20.0, 40.0, 33.0], &Mono);
    assert_eq!(
        l.rects,
        vec![
            [10.0, 20.0, 40.0, 33.0],
            [10.0, 20.0, 18.0, 9.0],
            [10.0, 33.0, 40.0, 20.0]
        ]
    );
}

#[test]
fn fills_share_what_is_left() {
    let root = Node::new(Kind::Row(group(
        vec![
            button("a").width(Size::Fixed(50.0)),
            button("b").width(Size::Fill(1.0)),
            button("c").width(Size::Fill(3.0)),
        ],
        10.0,
    )));
    let l = layout(&root, [0.0, 0.0, 250.0, 20.0], &Mono);
    // 250 - 50 - 2 gaps of 10 = 180: b gets 45, c 135
    assert_eq!(l.rects[1], [0.0, 0.0, 50.0, 20.0]);
    assert_eq!(l.rects[2], [60.0, 0.0, 45.0, 20.0]);
    assert_eq!(l.rects[3], [115.0, 0.0, 135.0, 20.0]);
}

#[test]
fn a_centred_column_centres_across() {
    let root = Node::new(Kind::Column(Group {
        children: vec![
            button("x").width(Size::Fixed(100.0)),
            button("y").width(Size::Fixed(40.0)),
        ],
        gap: 0.0,
        padding: 0.0,
        align: Align::Center,
    }));
    let l = layout(&root, [0.0, 0.0, 100.0, 40.0], &Mono);
    assert_eq!(l.rects[2], [30.0, 20.0, 40.0, 20.0]);
}

#[test]
fn a_grid_makes_rows() {
    let icons = (0..5)
        .map(|_| {
            Node::new(Kind::Icon {
                item: None,
                sprite: None,
            })
        })
        .collect();
    let root = Node::new(Kind::Grid {
        columns: 2,
        group: Group {
            children: icons,
            gap: 2.0,
            padding: 1.0,
            align: Align::Start,
        },
    });
    assert_eq!(
        natural(&root, &Mono),
        [2.0 * 16.0 + 2.0 + 2.0, 3.0 * 16.0 + 2.0 * 2.0 + 2.0]
    );
    let l = layout(&root, [0.0, 0.0, 36.0, 54.0], &Mono);
    assert_eq!(
        l.rects[5],
        [1.0, 37.0, 16.0, 16.0],
        "the fifth icon starts the third row"
    );
}

#[test]
fn a_scroll_area_lays_its_child_out_whole() {
    let rows = (0..10).map(|i| label(&format!("row {i}"))).collect();
    let column = Node::new(Kind::Column(group(rows, 1.0)));
    let root = Node::new(Kind::Scroll {
        child: Box::new(column),
    })
    .height(Size::Fixed(30.0));
    let l = layout(&root, [0.0, 0.0, 80.0, 30.0], &Mono);
    assert_eq!(
        l.rects[1],
        [0.0, 0.0, 72.0, 99.0],
        "the child is as high as its rows, the bar takes 8"
    );
}

#[test]
fn places_put_a_view_in_its_room() {
    let room = [100.0, 50.0, 176.0, 166.0];
    assert_eq!(Place::BELOW.rect(room, [64.0, 20.0]), [212.0, 220.0, 64.0, 20.0]);
    assert_eq!(Place::RIGHT.rect(room, [40.0, 20.0]), [280.0, 50.0, 40.0, 20.0]);
    assert_eq!(
        Place::CENTER.rect([0.0, 0.0, 300.0, 200.0], [100.0, 50.0]),
        [100.0, 75.0, 100.0, 50.0]
    );
    assert_eq!(
        Place::inside(8.0, 6.0).rect(room, [10.0, 10.0]),
        [108.0, 56.0, 10.0, 10.0]
    );
}
