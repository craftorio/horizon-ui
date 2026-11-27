//! Drawing: each widget from the game's own sprites (`gui/sprites/widget/*`, the long keys, the only ones that work:
//! task 1.5 of ui-core), so a resource pack changes ours as it changes vanilla's.

use crate::layout::{BAR_H, LINE_H};
use crate::state::{State, Tag};
use crate::text::{Lang, resolve};
use crate::tree::{Kind, Label, Node, Style};
use mod_api::client::hud_layout::PoseOp;
use mod_api::{ClientHost, DrawContext, GuiDraw, Identifier, Text};

pub const WHITE: u32 = 0xFFFF_FFFF;
/// Vanilla's label colours: on a button, on a dark screen, on a light panel, and grey.
pub const BUTTON_TEXT: u32 = 0xFFFF_FFFF;
pub const LIGHT_TEXT: u32 = 0xFFE0_E0E0;
pub const PANEL_TEXT: u32 = 0xFF40_4040;
pub const GREY_TEXT: u32 = 0xFFA0_A0A0;
/// The tint of a danger button: vanilla's button, red.
pub const DANGER: u32 = 0xFFFF_5050;

/// A widget sprite by its name, with `_highlighted` and `_disabled` as vanilla's.
fn sprite(name: &str, active: bool, hot: bool) -> String {
    if !active && name == "button" {
        return "gui/sprites/widget/button_disabled".into();
    }
    format!(
        "gui/sprites/widget/{name}{}",
        if hot && active { "_highlighted" } else { "" }
    )
}

/// Draws a state's widgets, all but the text fields (`crate::fields` draws them). `mouse` is the screen's mouse.
pub fn draw(draw: &mut dyn DrawContext, host: &dyn ClientHost, state: &State, mouse: [f32; 2]) {
    let nodes = state.nodes();
    let hover = state.hit(mouse);
    let mut clips: Vec<usize> = Vec::new();
    for (i, node) in nodes.iter().enumerate() {
        // close the clips of the scroll areas that do not hold this node
        let areas = state.scroll_areas(i);
        while clips.last().is_some_and(|c| !areas.contains(c)) {
            clips.pop();
            let _ = draw.pop_clip();
        }
        let Some(r) = state.rect(i) else { continue };
        if let Some(clip) = clips.last().and_then(|c| state.rect(*c))
            && (r[1] > clip[1] + clip[3] || r[1] + r[3] < clip[1])
        {
            continue;
        }
        let hot = hover == Some(i) || state.focus == Some(i);
        widget(draw, host, node, r, hot);
        if state.tag(i) == Tag::Scroll {
            if state.scroll_max(i) > 0.0 {
                draw.gui_nine_slice("gui/sprites/widget/scroller_background", state.track(i), WHITE);
                draw.gui_nine_slice("gui/sprites/widget/scroller", state.handle(i), WHITE);
            }
            let _ = draw.push_clip(r);
            clips.push(i);
        }
    }
    for _ in clips {
        let _ = draw.pop_clip();
    }
}

/// The tooltip of the node under the mouse, last, over everything.
pub fn tooltip(draw: &mut dyn DrawContext, host: &dyn ClientHost, state: &State, mouse: [f32; 2]) {
    if let Some(i) = state.tooltip_at(mouse) {
        let lines: Vec<Text> = state.nodes()[i]
            .tooltip
            .iter()
            .map(|l| Text::literal(resolve(&host, l)))
            .collect();
        let _ = draw.gui_tooltip(&lines, mouse);
    }
}

/// One widget in `r`.
pub fn widget(draw: &mut dyn DrawContext, host: &dyn ClientHost, node: &Node, r: [f32; 4], hot: bool) {
    let lang: &dyn Lang = &host;
    let active = node.active;
    match &node.kind {
        Kind::Panel { .. } => panel(draw, r),
        Kind::Label {
            text,
            color,
            shadow,
            scale,
        } => {
            let color = if active { *color } else { GREY_TEXT };
            if *scale == 1.0 {
                draw.text(&resolve(lang, text), [r[0], r[1]], color, *shadow);
            } else {
                big_text(draw, &resolve(lang, text), [r[0], r[1]], color, *shadow, *scale);
            }
        }
        Kind::Button {
            label,
            style: Style::Normal,
        } => {
            let _ = draw.widget_button(r, &Text::literal(resolve(lang, label)), active, hot);
        }
        Kind::Button {
            label,
            style: Style::Danger,
        } => {
            draw.gui_nine_slice(&sprite("button", active, hot), r, if active { DANGER } else { WHITE });
            centered(
                draw,
                &resolve(lang, label),
                r,
                if active { BUTTON_TEXT } else { GREY_TEXT },
            );
        }
        Kind::Checkbox { label, checked } => {
            let name = if *checked { "checkbox_selected" } else { "checkbox" };
            draw.gui_nine_slice(&sprite(name, true, hot), [r[0], r[1], 20.0, 20.0], WHITE);
            let color = if active { LIGHT_TEXT } else { GREY_TEXT };
            draw.text(&resolve(lang, label), [r[0] + 24.0, r[1] + 6.0], color, true);
        }
        Kind::Slider {
            label,
            min,
            max,
            value,
            step,
        } => {
            draw.gui_nine_slice(&sprite("slider", active, false), r, WHITE);
            let share = ((value - min) / (max - min)).clamp(0.0, 1.0) as f32;
            let handle = [r[0] + share * (r[2] - 8.0), r[1], 8.0, r[3]];
            draw.gui_nine_slice(&sprite("slider_handle", active, hot), handle, WHITE);
            let shown = if *step >= 1.0 || *step == 0.0 && (max - min) >= 10.0 {
                format!("{}", value.round())
            } else {
                format!("{value:.2}")
            };
            let text = format!("{}: {shown}", resolve(lang, label));
            centered(draw, &text, r, if active { BUTTON_TEXT } else { GREY_TEXT });
        }
        Kind::Cycle { label, options, index } => {
            let option = options.get(*index).map(|o| resolve(lang, o)).unwrap_or_default();
            let text = format!("{}: {option}", resolve(lang, label));
            let _ = draw.widget_button(r, &Text::literal(text), active, hot);
        }
        Kind::Icon { item, sprite } => {
            if let Some(item) = item
                .as_deref()
                .and_then(|i| Identifier::parse(i).ok())
                .and_then(|id| host.item_key(&id))
            {
                draw.item(item, [r[0], r[1]], r[2].min(r[3]));
            } else if let Some(s) = sprite {
                draw.gui_nine_slice(s, r, WHITE);
            }
        }
        Kind::Progress { value, label, color } => {
            let mut y = r[1];
            if let Some(label) = label {
                centered_at(draw, &resolve(lang, label), r[0] + r[2] / 2.0, y, WHITE);
                y += LINE_H + 2.0;
            }
            bar(draw, [r[0], y, r[2], BAR_H], *value, color.name());
        }
        _ => {}
    }
}

/// A line of text `scale` times as big, as the death screen's title (`GuiDraw` with a scaled pose).
pub fn big_text(draw: &mut dyn DrawContext, text: &str, at: [f32; 2], color: u32, shadow: bool, scale: f32) {
    let ops = [
        GuiDraw::Push(vec![PoseOp::Translate(at[0], at[1]), PoseOp::Scale(scale, scale)]),
        GuiDraw::Text {
            text: Text::literal(text),
            x: 0,
            y: 0,
            color,
            shadow,
        },
        GuiDraw::Pop,
    ];
    let _ = draw.gui_paint(&ops);
}

/// A boss bar: its background, and its progress over the first `value` of it.
pub fn bar(draw: &mut dyn DrawContext, r: [f32; 4], value: f32, color: &str) {
    let v = value.clamp(0.0, 1.0);
    let bg = format!("gui/sprites/boss_bar/{color}_background");
    let fg = format!("gui/sprites/boss_bar/{color}_progress");
    draw.sprite(&bg, [0.0, 0.0, 182.0, 5.0], r, None);
    if v > 0.0 {
        draw.sprite(&fg, [0.0, 0.0, 182.0 * v, 5.0], [r[0], r[1], r[2] * v, r[3]], None);
    }
}

/// A line of text with a shadow, centred in `r`, as on vanilla's buttons.
pub fn centered(draw: &mut dyn DrawContext, text: &str, r: [f32; 4], color: u32) {
    centered_at(draw, text, r[0] + r[2] / 2.0, r[1] + (r[3] - 8.0) / 2.0, color);
}

pub fn centered_at(draw: &mut dyn DrawContext, text: &str, cx: f32, y: f32, color: u32) {
    let w = draw.text_width(text);
    draw.text(text, [(cx - w / 2.0).floor(), y.floor()], color, true);
}

/// Vanilla's container panel: light grey with a white top-left edge, a dark bottom-right edge and a black outline with
/// cut corners (as `generic_54.png` draws it).
pub fn panel(draw: &mut dyn DrawContext, [x, y, w, h]: [f32; 4]) {
    let black = 0xFF00_0000;
    draw.fill([x + 2.0, y, w - 4.0, 1.0], black);
    draw.fill([x + 2.0, y + h - 1.0, w - 4.0, 1.0], black);
    draw.fill([x, y + 2.0, 1.0, h - 4.0], black);
    draw.fill([x + w - 1.0, y + 2.0, 1.0, h - 4.0], black);
    draw.fill([x + 1.0, y + 1.0, 1.0, 1.0], black);
    draw.fill([x + w - 2.0, y + 1.0, 1.0, 1.0], black);
    draw.fill([x + 1.0, y + h - 2.0, 1.0, 1.0], black);
    draw.fill([x + w - 2.0, y + h - 2.0, 1.0, 1.0], black);
    draw.fill([x + 1.0, y + 1.0, w - 2.0, h - 2.0], 0xFFC6_C6C6);
    draw.fill([x + 2.0, y + 1.0, w - 4.0, 2.0], WHITE);
    draw.fill([x + 1.0, y + 2.0, 2.0, h - 5.0], WHITE);
    draw.fill([x + 3.0, y + h - 3.0, w - 5.0, 2.0], 0xFF55_5555);
    draw.fill([x + w - 3.0, y + 3.0, 2.0, h - 5.0], 0xFF55_5555);
}

/// Vanilla's slot: 18 pixels, dark top-left, white bottom-right; `at` is where the item goes (16 pixels).
pub fn slot(draw: &mut dyn DrawContext, at: [f32; 2]) {
    let [x, y] = [at[0] - 1.0, at[1] - 1.0];
    draw.fill([x, y, 18.0, 18.0], 0xFF37_3737);
    draw.fill([x + 1.0, y + 1.0, 17.0, 17.0], WHITE);
    draw.fill([x + 1.0, y + 1.0, 16.0, 16.0], 0xFF8B_8B8B);
}

/// A label as one string (for narration and logs).
pub fn plain(host: &dyn ClientHost, label: &Label) -> String {
    resolve(&host, label)
}
