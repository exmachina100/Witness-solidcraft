//! The list of steps at the left: each step has its number and its main size, and the command that
//! runs opens in the list, as the next step.

use std::collections::BTreeMap;

use egui::{Align2, FontId, Rect, pos2, vec2};
use serde_json::Value;
use solidcraft_theme::Tokens;

use crate::SolveApp;

/// The width of the panel: a command's window fits in it.
pub(crate) const WIDTH: f32 = 272.0;
/// The room a step's number takes.
pub(crate) const NUMBER: f32 = 24.0;

#[derive(Default)]
pub(crate) struct State {
    /// Where the rows ended when the list was last drawn, and in which frame.
    rows: Option<(Rect, u64)>,
    /// How high the open command's window was when it was last drawn.
    pub window: f32,
    /// Each step's main size, for the revision of the design they are of.
    sizes: Option<((u64, u64), BTreeMap<u64, String>)>,
}

/// The list drew its rows down to `bottom`.
pub(crate) fn drawn(app: &mut SolveApp, ui: &egui::Ui, bottom: f32) {
    if super::on(app) {
        let room = ui.max_rect();
        app.shell.witness.steps.rows = Some((Rect::from_min_max(room.min, pos2(room.right(), bottom)), ui.ctx().cumulative_frame_nr()));
    }
}

/// Where something that belongs to the list opens, `height` high: under the last step, or over the
/// last ones where the panel has no more room. `None` while no panel is at the left.
pub(crate) fn place(app: &SolveApp, ctx: &egui::Context, height: f32) -> Option<Rect> {
    let panels = crate::shell::left_panels(app);
    let column = panels.iter().copied().reduce(Rect::union)?;
    let t = Tokens::get();
    let rows = app.shell.witness.steps.rows.filter(|(_, frame)| frame + 2 >= ctx.cumulative_frame_nr()).map(|(rows, _)| rows);
    // The panel is as high as its rows; what opens under it has the rest of the window.
    let bottom = crate::shell::bottom_readout_rect(app, app.shell.content.unwrap_or(column)).bottom() - t.space_8;
    let lowest = bottom.max(column.bottom()) - height;
    // The panel's header and its tabs stay in sight.
    let highest = column.top() + 44.0;
    let top = rows.map_or(lowest, |_| column.bottom() + t.space_6).min(lowest).max(highest);
    Some(Rect::from_min_size(pos2(column.left(), top), vec2(column.width(), height)))
}

/// Where the open command's window goes, as the dialogs place it.
pub(crate) fn window(app: &SolveApp, ctx: &egui::Context) -> Option<Rect> {
    let height = app.shell.witness.steps.window;
    place(app, ctx, if height > 0.0 { height } else { 340.0 })
}

/// Draw a step's number and its main size on its row.
pub(crate) fn decorate(app: &mut SolveApp, ui: &egui::Ui, row: Rect, number: usize, feature: u64, dim: bool) {
    let t = Tokens::get();
    let ink = t.text_dim.gamma_multiply(if dim { 0.5 } else { 1.0 });
    let font = FontId::proportional((t.font_small - 1.0).max(8.0));
    ui.painter().text(pos2(row.left() + 4.0, row.center().y), Align2::LEFT_CENTER, format!("{number:02}"), font.clone(), ink);
    if let Some(size) = size_of(app, feature) {
        ui.painter().text(pos2(row.right() - 6.0, row.center().y), Align2::RIGHT_CENTER, size, font, ink);
    }
}

/// The width a step's main size takes on its row.
pub(crate) fn size_width(app: &mut SolveApp, ui: &egui::Ui, feature: u64) -> f32 {
    let t = Tokens::get();
    size_of(app, feature)
        .map_or(0.0, |size| ui.painter().layout_no_wrap(size, FontId::proportional((t.font_small - 1.0).max(8.0)), t.text_dim).size().x + t.space_8)
}

fn size_of(app: &mut SolveApp, feature: u64) -> Option<String> {
    let key = (app.session.uid, app.session.revision);
    if app.shell.witness.steps.sizes.as_ref().is_none_or(|(of, _)| *of != key) {
        let doc = &app.session.doc;
        let sizes = doc
            .features
            .iter()
            .filter(|feature| !matches!(feature.kind, solidcraft_engine::doc::FeatureKind::Sketch { .. }))
            .filter_map(|feature| Some((feature.id, main_size(&serde_json::to_value(&feature.kind).ok()?, &|text| worked_out(doc, text))?)))
            .collect();
        app.shell.witness.steps.sizes = Some((key, sizes));
    }
    app.shell.witness.steps.sizes.as_ref()?.1.get(&feature).cloned()
}

/// The size that tells most about a feature, from its saved form: a block's three, else its first
/// distance, radius, thickness, angle or count.
fn main_size(kind: &Value, value: &dyn Fn(&str) -> String) -> Option<String> {
    let find = |key: &str, depth| find(kind, key, depth).map(|text| value(&text));
    let block = ["length", "width", "height"].map(|key| find(key, 2));
    if let [Some(l), Some(w), Some(h)] = &block {
        return Some(short(&format!("{l} × {w} × {h}")));
    }
    if let Some(diameter) = find("diameter", 3) {
        return Some(short(&format!("Ø {diameter}")));
    }
    if let Some(radius) = find("radius", 2) {
        return Some(short(&format!("R {radius}")));
    }
    if let Some(angle) = find("angle", 2) {
        let angle = angle.trim_end_matches("deg").trim_end().to_owned();
        return Some(short(&format!("{angle}°")));
    }
    ["distance", "thickness", "offset", "count"].iter().find_map(|key| find(key, 3)).map(|text| short(&text))
}

/// A length written with parameters, as the number it is now; any other text as it is.
fn worked_out(doc: &solidcraft_engine::doc::Document, text: &str) -> String {
    if text.parse::<f64>().is_ok() {
        return text.to_owned();
    }
    match doc.eval(text, solidcraft_engine::doc::expr::Kind::Length) {
        Ok(mm) => {
            let shown = crate::length_input::model(doc, (mm * 100.0).round() / 100.0);
            shown.trim_end_matches(char::is_alphabetic).trim_end().to_owned()
        }
        Err(_) => text.to_owned(),
    }
}

/// The text of `key` in `value` or in what it holds, at most `depth` objects down.
fn find(value: &Value, key: &str, depth: usize) -> Option<String> {
    let map = value.as_object()?;
    if let Some(found) = map.get(key) {
        let text = match found {
            Value::String(text) => text.trim().trim_end_matches("mm").trim().to_owned(),
            Value::Number(number) => number.to_string(),
            _ => String::new(),
        };
        if !text.is_empty() {
            return Some(text);
        }
    }
    if depth == 0 {
        return None;
    }
    map.values().find_map(|inner| find(inner, key, depth - 1))
}

/// A long expression keeps its beginning.
fn short(text: &str) -> String {
    const MOST: usize = 16;
    if text.chars().count() <= MOST { text.to_owned() } else { text.chars().take(MOST - 1).chain(['…']).collect() }
}

/// The step the open dialog is: its number, and how many steps there are with it.
pub(crate) fn number(app: &SolveApp) -> (usize, usize) {
    let features = &app.session.doc.features;
    match app.dialog.as_ref().and_then(|dialog| dialog.editing) {
        Some((id, _)) => (features.iter().position(|feature| feature.id == id).map_or(features.len(), |at| at + 1), features.len()),
        None => (features.len() + 1, features.len() + 1),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_step_shows_the_size_that_tells_most() {
        assert_eq!(main_size(&json!({"length": "80 mm", "width": "50", "height": "8 mm"}), &str::to_owned).as_deref(), Some("80 × 50 × 8"));
        assert_eq!(main_size(&json!({"radius": "2 mm", "edges": []}), &str::to_owned).as_deref(), Some("R 2"));
        assert_eq!(main_size(&json!({"extent": {"type": "distance", "distance": "10 mm"}}), &str::to_owned).as_deref(), Some("10"));
        assert_eq!(main_size(&json!({"plane": "XY"}), &str::to_owned), None);
        assert_eq!(main_size(&json!({"distance": "a_very_long_parameter_name * 2"}), &str::to_owned).map(|s| s.chars().count()), Some(16));
    }
}
