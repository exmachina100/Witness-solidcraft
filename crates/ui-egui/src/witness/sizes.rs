//! Sizes, the third tab of the panel at the left: the design's named sizes and the sizes its steps
//! have, each in a box to type in. The whole table (Parameters) is one click away.

use egui::{Align2, FontId, Rect, Sense, pos2, vec2};
use serde_json::{Value, json};
use solidcraft_theme::Tokens;

use crate::SolveApp;
use crate::ui_kit::{self, BackingTooltipExt as _};

#[derive(Default)]
pub(crate) struct State {
    /// The tab is in front.
    pub open: bool,
    /// The sizes, and the design and revision they are of.
    rows: Option<((u64, u64), Vec<Row>)>,
    /// The size that is typed now, and what is in its box.
    typing: Option<(String, String)>,
    /// Why the last change was refused.
    error: Option<String>,
}

/// One size: its name in the design, what the list calls it, and what it is set to.
#[derive(Clone, Debug, PartialEq)]
struct Row {
    name: String,
    label: String,
    expression: String,
    named: bool,
}

fn rows_of(reply: &Value) -> Vec<Row> {
    let text = |row: &Value, key: &str| row.get(key).and_then(Value::as_str).unwrap_or_default().to_owned();
    reply
        .get("parameters")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .map(|row| {
            let (name, feature, input) = (text(row, "name"), text(row, "feature"), text(row, "input"));
            let named = text(row, "source") == "user";
            let label = match (named, feature.is_empty()) {
                (true, _) => name.clone(),
                // A size in an outline has only its number.
                (false, true) => tr!("witness.sizes.outline", name = &name),
                (false, false) => format!("{feature} · {input}"),
            };
            Row { label, expression: text(row, "expression"), named, name }
        })
        .collect()
}

fn rows(app: &mut SolveApp) -> Vec<Row> {
    let key = (app.session.uid, app.session.revision);
    if app.shell.witness.sizes.rows.as_ref().is_none_or(|(of, _)| *of != key) {
        let rows = app.session.execute("parameters.list", &json!({})).map(|reply| rows_of(&reply)).unwrap_or_default();
        app.shell.witness.sizes.rows = Some((key, rows));
    }
    app.shell.witness.sizes.rows.as_ref().map(|(_, rows)| rows.clone()).unwrap_or_default()
}

/// Draw the tab beside Steps and Parts, and the list when it is in front.
pub(crate) fn show(app: &mut SolveApp, ctx: &egui::Context) {
    if !super::plain(app) || app.home.open {
        return;
    }
    let Some((header, tabs, outer)) = panel(app) else { return };
    let t = Tokens::get();
    let label = tr!("witness.sizes");
    let font = FontId::proportional(t.font_body);
    let width = ctx.fonts_mut(|fonts| fonts.layout_no_wrap(label.to_owned(), font.clone(), t.text).size().x) + 2.0 * t.space_8;
    let last = tabs.last().map_or(header.left(), |(_, tab)| tab.right());
    let at = Rect::from_min_size(pos2(last, header.top()), vec2(width, header.height()));
    let open = app.shell.witness.sizes.open;
    crate::scenario::publish_target("witness:sizes", at);
    let mut chosen = None;
    ui_kit::Container::new(ctx, ui_kit::Surface::Panel).area(egui::Id::unique("sc_witness_sizes_tab")).order(egui::Order::Middle).fixed_pos(if open { header.min } else { at.min }).fade_in(false).show(
        ctx,
        |ui| {
            let strip = if open { Rect::from_min_max(pos2(tabs.first().map_or(at.left(), |(_, tab)| tab.left()), at.top()), at.max) } else { at };
            ui.allocate_rect(strip, Sense::hover());
            if open {
                // The tabs under it are drawn as they are while this one is in front.
                ui.painter().rect_filled(strip.shrink2(vec2(0.0, 1.0)), 0.0, t.panel);
                for (instance, tab) in &tabs {
                    let name = if *instance == "history" { tr!("witness.panel.steps") } else { tr!("witness.panel.parts") };
                    let response = ui.interact(*tab, ui.scope_id().with(("witness_tab", *instance)), Sense::click());
                    let ink = if response.hovered() { t.text } else { t.text_dim };
                    ui.painter().text(tab.center(), Align2::CENTER_CENTER, name, font.clone(), ink);
                    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Tab, true, false, name));
                    if response.clicked() {
                        chosen = Some(Some(*instance));
                    }
                }
            }
            let response = ui.interact(at, ui.scope_id().with("witness_sizes"), Sense::click());
            let ink = if open || response.hovered() { t.text } else { t.text_dim };
            let face = if open { ui_kit::type_face::semibold(t.font_body) } else { font.clone() };
            ui.painter().text(at.center(), Align2::CENTER_CENTER, label, face, ink);
            response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Tab, true, open, label));
            if response.backing_on_hover_text(tr!("witness.sizes_tip")).clicked() {
                chosen = Some(None);
            }
        },
    );
    match chosen {
        Some(Some(instance)) => {
            app.shell.witness.sizes.open = false;
            if let Err(reason) = crate::panel_runtime::show_tab(app, instance) {
                log::warn!("witness layout: {reason}");
            }
        }
        Some(None) => app.shell.witness.sizes.open = true,
        None => {}
    }
    if app.shell.witness.sizes.open {
        let room = crate::shell::bottom_readout_rect(app, app.shell.content.unwrap_or(outer));
        let most = (room.bottom() - t.space_8 - header.bottom()).max(outer.bottom() - header.bottom());
        let shown = super::card::show(app, ctx, "witness:sizes_list", header.left_bottom(), outer.width(), most, list);
        // The list is at least as high as the panel it covers.
        if shown.bottom() < outer.bottom() {
            let rest = Rect::from_min_max(shown.left_bottom() - vec2(0.0, t.space_8), outer.max);
            ctx.layer_painter(egui::LayerId::new(egui::Order::Middle, egui::Id::unique("sc_witness_sizes_rest"))).rect_filled(rest, t.radius_md, t.panel);
        }
    }
}

/// The panel with the Steps and the Parts: its header, its tabs and its bounds, while it is open.
#[allow(clippy::type_complexity)]
fn panel(app: &SolveApp) -> Option<(Rect, Vec<(&'static str, Rect)>, Rect)> {
    let rect = crate::panel_runtime::egui_rect;
    let sections = &app.universal_panel_frame()?.layout.sections;
    let name = |id: &str| ["history", "browser"].into_iter().find(|name| *name == id);
    let section = sections.iter().find(|section| section.tabs.len() == 2 && section.tabs.iter().all(|tab| name(&tab.instance.0).is_some()))?;
    if section.collapsed {
        return None;
    }
    let tabs = section.tabs.iter().filter_map(|tab| Some((name(&tab.instance.0)?, rect(tab.bounds)))).collect();
    Some((rect(section.header), tabs, rect(section.outer)))
}

fn list(app: &mut SolveApp, ui: &mut egui::Ui) {
    let rows = rows(app);
    let (named, steps): (Vec<&Row>, Vec<&Row>) = rows.iter().partition(|row| row.named);
    if named.is_empty() {
        super::card::note(ui, tr!("witness.sizes.none"));
    }
    let mut change = None;
    for row in &named {
        change = field(app, ui, row).or(change);
    }
    if !steps.is_empty() {
        super::card::heading(ui, tr!("witness.sizes.steps"));
        for row in &steps {
            change = field(app, ui, row).or(change);
        }
    }
    if let Some((name, expression)) = change {
        let result = app.run("parameters.change", json!({"name": name, "expression": expression}));
        app.shell.witness.sizes.error = result.err();
    }
    if let Some(error) = &app.shell.witness.sizes.error {
        ui_kit::text(ui, error, ui_kit::Text::Error("witness.sizes"));
    }
    ui.add_space(Tokens::get().space_4);
    let all = ui_kit::button(ui, tr!("witness.sizes.all"), ui_kit::Button::Normal);
    crate::scenario::publish_target("witness:sizes:all", all.rect);
    if all.backing_on_hover_text(tr!("witness.sizes.all_tip")).clicked() {
        app.start("parameters.change");
    }
}

/// A size's row: its name, and the box with what it is set to. Enter or a click elsewhere sets it.
fn field(app: &mut SolveApp, ui: &mut egui::Ui, row: &Row) -> Option<(String, String)> {
    let t = Tokens::get();
    let (line, _) = ui.allocate_exact_size(vec2(ui.available_width(), t.control_height.max(26.0)), Sense::hover());
    let split = line.left() + line.width() * 0.56;
    let font = FontId::proportional(t.font_small);
    let name = ui.painter().layout(row.label.clone(), font, if row.named { t.text } else { t.text_dim }, f32::INFINITY);
    ui.painter().with_clip_rect(Rect::from_min_max(line.min, pos2(split - t.space_4, line.bottom()))).galley(
        pos2(line.left(), line.center().y - name.size().y / 2.0),
        name,
        t.text,
    );
    let typing = &mut app.shell.witness.sizes.typing;
    let mut text = typing.as_ref().filter(|(name, _)| *name == row.name).map_or_else(|| row.expression.clone(), |(_, text)| text.clone());
    let at = Rect::from_min_max(pos2(split, line.top()), line.max);
    let id = ui.scope_id().with(("witness_size", &row.name));
    crate::scenario::publish_target(&format!("witness:size:{}", row.name), at);
    let (enter, response) =
        ui.scope_builder(egui::UiBuilder::new().max_rect(at).id_salt(id), |ui| ui_kit::checked_field(ui, &mut text, "", false)).inner;
    if enter || response.lost_focus() {
        *typing = None;
        let cancelled = ui.input(|input| input.key_pressed(egui::Key::Escape));
        return (!cancelled && text.trim() != row.expression && !text.trim().is_empty()).then(|| (row.name.clone(), text.trim().to_owned()));
    }
    // What is typed stays in the box until it is set, whether or not the window has the keyboard now.
    if response.changed() || ui.memory(|memory| memory.has_focus(response.id)) {
        *typing = Some((row.name.clone(), text));
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_size_is_called_by_its_name_or_by_its_step() {
        let rows = rows_of(&json!({"parameters": [
            {"name": "width", "source": "user", "expression": "80 mm"},
            {"name": "d4", "source": "feature", "feature": "Fillet1", "input": "Radius", "expression": "6 mm"},
            {"name": "d1", "source": "sketch", "expression": "width"},
        ]}));
        assert_eq!(rows.iter().map(|row| row.label.as_str()).collect::<Vec<_>>(), ["width", "Fillet1 · Radius", "Outline d1"]);
        assert_eq!(rows.iter().map(|row| row.named).collect::<Vec<_>>(), [true, false, false]);
        assert!(rows_of(&json!({})).is_empty());
    }
}
