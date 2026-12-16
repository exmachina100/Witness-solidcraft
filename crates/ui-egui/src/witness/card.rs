//! A card at the left of the view, under the row: the Sizes list and the Finish stage's settings.

use egui::{Pos2, Rect, Sense, Vec2, vec2};
use solidcraft_theme::Tokens;

use crate::SolveApp;
use crate::ui_kit::{Container, Surface};

/// Draw a card with its top left corner at `at`, as high as its content was when it was last drawn
/// and at most `most` high; what is past that scrolls. Returns where the card is.
pub(super) fn show(
    app: &mut SolveApp,
    ctx: &egui::Context,
    id: &'static str,
    at: Pos2,
    width: f32,
    most: f32,
    add: impl FnOnce(&mut SolveApp, &mut egui::Ui),
) -> Rect {
    let t = Tokens::get();
    let key = egui::Id::unique(id);
    let content = ctx.data(|data| data.get_temp::<f32>(key)).unwrap_or(260.0);
    let height = (content + 2.0 * t.space_12).min(most).max(60.0);
    let rect = Rect::from_min_size(at, vec2(width, height));
    let container = Container::new(ctx, Surface::Panel);
    let frame = container.frame(ctx, t.panel, crate::frame::Side::Left);
    container.area(key.with("area")).order(egui::Order::Middle).fixed_pos(at).fade_in(false).show(ctx, |ui| {
        let (outer, _) = ui.allocate_exact_size(rect.size(), Sense::click());
        Container::paint_frame(ui.painter(), frame, outer);
        let inner = outer.shrink(t.space_12);
        let mut body = ui.new_child(egui::UiBuilder::new().max_rect(inner).layout(egui::Layout::top_down(egui::Align::Min)));
        body.set_clip_rect(outer.intersect(ui.clip_rect()));
        let shown = egui::ScrollArea::vertical().id_salt(key.with("scroll")).auto_shrink([false, false]).show(&mut body, |ui| {
            ui.set_width(inner.width());
            ui.spacing_mut().item_spacing = Vec2::new(t.space_8, t.space_6);
            crate::ui_kit::scope(ui, |ui| add(app, ui));
        });
        let wanted = shown.content_size.y;
        if (wanted - content).abs() > 0.5 {
            ctx.data_mut(|data| data.insert_temp(key, wanted));
            ctx.request_repaint();
        }
    });
    crate::scenario::publish_rect(id, rect);
    rect
}

/// A small heading over a group of settings.
pub(super) fn heading(ui: &mut egui::Ui, text: &str) {
    let t = Tokens::get();
    ui.add_space(t.space_4);
    ui.label(egui::RichText::new(text).font(crate::ui_kit::type_face::semibold(t.font_small)).color(t.text));
}

/// A line of help.
pub(super) fn note(ui: &mut egui::Ui, text: &str) {
    let t = Tokens::get();
    ui.add(egui::Label::new(egui::RichText::new(text).size(t.font_small).color(t.text_dim)).wrap());
}
