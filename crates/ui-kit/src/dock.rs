//! The parts of the Witness layout's bars: a stage of the row along the top, a tool of the bar at
//! the bottom of the view, and a miniature of a view layout. The host gives each one its place.

use egui::{FontId, Rect, Response, Sense, Stroke, StrokeKind, Ui, pos2, vec2};
use solidcraft_theme::Tokens;

use crate::{icons, type_face};

/// The height of a tool in the bar.
pub const TOOL_HEIGHT: f32 = 56.0;
/// The height of a stage, and of a button beside it.
pub const STAGE_HEIGHT: f32 = 30.0;
/// The height of an answer (Done, Cancel) in the bar.
pub const ANSWER_HEIGHT: f32 = 40.0;
const TOOL_MIN_WIDTH: f32 = 68.0;
const TOOL_MAX_WIDTH: f32 = 128.0;
const TOOL_ICON: f32 = 22.0;
const NAME_MAX_WIDTH: f32 = 220.0;
const STAGE_ICON: f32 = 18.0;

/// How a dock button is drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DockKind {
    /// An icon with its name below, and a second name below that.
    #[default]
    Tool,
    /// The one answer that finishes the step: filled.
    Primary,
    /// An answer beside the primary one.
    Plain,
    /// What is in the hand: an icon, a name and a dimmer line below it, on no button.
    Name,
}

/// One button of a dock.
#[derive(Clone, Copy, Debug, Default)]
pub struct DockButton<'a> {
    pub key: &'a str,
    pub icon: &'a str,
    pub label: &'a str,
    /// The second, dimmer name of a tool.
    pub hint: &'a str,
    pub enabled: bool,
    pub selected: bool,
    pub kind: DockKind,
}

impl DockButton<'_> {
    fn fonts(&self) -> (FontId, FontId) {
        let t = Tokens::get();
        (type_face::medium(t.font_small), FontId::proportional((t.font_small - 1.5).max(8.0)))
    }

    /// The width the button asks for.
    pub fn width(&self, ctx: &egui::Context) -> f32 {
        let t = Tokens::get();
        let (label, hint) = self.fonts();
        let measure = |text: &str, font: FontId| ctx.fonts_mut(|fonts| fonts.layout_no_wrap(text.to_owned(), font, t.text).size().x);
        let text = measure(self.label, label).max(measure(self.hint, hint));
        let icon = if self.icon.is_empty() { 0.0 } else { STAGE_ICON + t.space_6 };
        match self.kind {
            DockKind::Tool => (text + t.space_8 * 2.0).clamp(TOOL_MIN_WIDTH, TOOL_MAX_WIDTH),
            DockKind::Name => (text + icon + t.space_8 * 2.0).min(NAME_MAX_WIDTH),
            DockKind::Primary | DockKind::Plain => text + icon + t.space_14 * 2.0,
        }
    }

    /// Draw the button in `rect`.
    pub fn show(&self, ui: &mut Ui, rect: Rect) -> Response {
        let t = Tokens::get();
        let sense = if self.enabled { Sense::click() } else { Sense::hover() };
        let response = ui.interact(rect, ui.scope_id().with(("dock", self.key)), sense);
        let hovered = self.enabled && response.hovered();
        let fade = if self.enabled { 1.0 } else { 0.4 };
        let (label_font, hint_font) = self.fonts();
        let primary = self.kind == DockKind::Primary && self.enabled;
        let fill = if primary {
            Some(t.form_primary_fill)
        } else if self.kind != DockKind::Name && (hovered || self.selected) {
            Some(t.hover)
        } else {
            None
        };
        if let Some(fill) = fill {
            ui.painter().rect_filled(rect, t.radius_md, fill);
        }
        if self.selected {
            underline(ui, rect);
        }
        if self.kind == DockKind::Plain {
            ui.painter().rect_stroke(rect, t.radius_md, Stroke::new(1.0, t.control_border), StrokeKind::Inside);
        }
        if response.has_focus() {
            ui.painter().rect_stroke(rect, t.radius_md, Stroke::new(2.0, t.accent), StrokeKind::Inside);
        }
        let ink = if primary { t.on_accent } else { t.text }.gamma_multiply(fade);
        let clip = ui.painter().with_clip_rect(rect.shrink2(vec2(t.space_2, 0.0)).intersect(ui.clip_rect()));
        let line = |text: &str, font: FontId, color: egui::Color32| {
            let mut job = egui::text::LayoutJob::simple_singleline(text.to_owned(), font, color);
            job.wrap = egui::text::TextWrapping::truncate_at_width(rect.width() - t.space_4);
            ui.painter().layout_job(job)
        };
        if self.kind == DockKind::Name {
            let left = rect.left() + t.space_8;
            let icon = if self.icon.is_empty() { 0.0 } else { STAGE_ICON + t.space_6 };
            if icon > 0.0 {
                let at = Rect::from_center_size(pos2(left + STAGE_ICON / 2.0, rect.center().y), vec2(STAGE_ICON, STAGE_ICON));
                icons::paint_icon(ui.painter(), at, self.icon, 1.0);
            }
            let (label, hint) = (line(self.label, label_font, ink), line(self.hint, hint_font, t.text_dim));
            let height = label.size().y + if self.hint.is_empty() { 0.0 } else { hint.size().y + 1.0 };
            let top = rect.center().y - height / 2.0;
            let below = top + label.size().y + 1.0;
            clip.galley(pos2(left + icon, top), label, ink);
            clip.galley(pos2(left + icon, below), hint, t.text_dim);
        } else if self.kind == DockKind::Tool {
            let icon = Rect::from_center_size(pos2(rect.center().x, rect.top() + 5.0 + TOOL_ICON / 2.0), vec2(TOOL_ICON, TOOL_ICON));
            icons::paint_icon(ui.painter(), icon, self.icon, fade);
            let (label, hint) = (line(self.label, label_font, ink), line(self.hint, hint_font, t.text_dim.gamma_multiply(fade)));
            let (label_at, hint_at) = (
                pos2(rect.center().x - label.size().x / 2.0, icon.bottom() + 2.0),
                pos2(rect.center().x - hint.size().x / 2.0, rect.bottom() - 3.0 - hint.size().y),
            );
            clip.galley(label_at, label, ink);
            clip.galley(hint_at, hint, ink);
        } else {
            let galley = ui.painter().layout_no_wrap(self.label.to_owned(), label_font, ink);
            let icon = if self.icon.is_empty() { 0.0 } else { STAGE_ICON + t.space_6 };
            let left = rect.center().x - (galley.size().x + icon) / 2.0;
            if icon > 0.0 {
                icons::paint_ink(
                    ui.painter(),
                    Rect::from_center_size(pos2(left + STAGE_ICON / 2.0, rect.center().y), vec2(STAGE_ICON, STAGE_ICON)),
                    self.icon,
                    ink,
                );
            }
            clip.galley(pos2(left + icon, rect.center().y - galley.size().y / 2.0), galley, ink);
        }
        self.finish(ui, &response);
        response
    }

    /// Draw the button as a stage of the row along the top: its name on one line, the icon left
    /// out where the two do not fit.
    pub fn show_stage(&self, ui: &mut Ui, rect: Rect) -> Response {
        let t = Tokens::get();
        let response = ui.interact(rect, ui.scope_id().with(("dock", self.key)), if self.enabled { Sense::click() } else { Sense::hover() });
        if self.selected || (self.enabled && response.hovered()) {
            ui.painter().rect_filled(rect, t.radius_md, t.hover);
        }
        if self.selected {
            underline(ui, rect);
        }
        if response.has_focus() {
            ui.painter().rect_stroke(rect, t.radius_md, Stroke::new(2.0, t.accent), StrokeKind::Inside);
        }
        let fade = if self.enabled { 1.0 } else { 0.4 };
        let ink = t.text.gamma_multiply(fade);
        let font = if self.selected { type_face::semibold(t.font_small) } else { type_face::medium(t.font_small) };
        let galley = ui.painter().layout_no_wrap(self.label.to_owned(), font, ink);
        let with_icon = !self.icon.is_empty() && rect.width() >= galley.size().x + STAGE_ICON + t.space_6 + t.space_4 * 2.0;
        let icon = if with_icon { STAGE_ICON + t.space_6 } else { 0.0 };
        let left = (rect.center().x - (galley.size().x + icon) / 2.0).max(rect.left() + t.space_2);
        if with_icon {
            let at = Rect::from_center_size(pos2(left + STAGE_ICON / 2.0, rect.center().y), vec2(STAGE_ICON, STAGE_ICON));
            icons::paint_icon(ui.painter(), at, self.icon, fade);
        }
        let clip = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
        clip.galley(pos2(left + icon, rect.center().y - galley.size().y / 2.0), galley, ink);
        self.finish(ui, &response);
        response
    }

    fn finish(&self, ui: &Ui, response: &Response) {
        if self.enabled && response.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, self.enabled, self.selected, self.label));
    }
}

/// The accent line under what is chosen.
fn underline(ui: &Ui, rect: Rect) {
    let t = Tokens::get();
    let line = Rect::from_min_max(pos2(rect.left() + 3.0, rect.bottom() - 2.0), pos2(rect.right() - 3.0, rect.bottom()));
    ui.painter().rect_filled(line, 1, t.chip);
}

/// A button that shows the miniature of view layout `layout` (`layout.single`, `layout.grid`…).
pub fn layout_button(ui: &mut Ui, rect: Rect, layout: &str, selected: bool) -> Response {
    let t = Tokens::get();
    let response = ui.interact(rect, ui.scope_id().with(("dock_layout", layout)), Sense::click());
    if selected || response.hovered() {
        ui.painter().rect_filled(rect, t.radius_md, t.hover);
    }
    if selected {
        underline(ui, rect);
    }
    if response.has_focus() {
        ui.painter().rect_stroke(rect, t.radius_md, Stroke::new(2.0, t.accent), StrokeKind::Inside);
    }
    let ink = if selected { t.text } else { t.text_dim };
    crate::app_bar::paint_layout_glyph(ui.painter(), Rect::from_center_size(rect.center(), vec2(16.0, 16.0)), layout, ink);
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response
}
