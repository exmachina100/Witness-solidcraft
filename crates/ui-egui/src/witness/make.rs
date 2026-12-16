//! The Make stage: whether the design can be printed, beside what it is made of.

use egui::{FontId, Rect, Sense, pos2, vec2};
use serde_json::{Value, json};
use solidcraft_theme::Tokens;

use super::Stage;
use crate::SolveApp;
use crate::ui_kit::{BackingTooltipExt as _, Container, Surface};

/// The printers' plates the card checks against, in millimetres; a click takes the next one.
const PLATES: [u32; 5] = [180, 220, 256, 300, 350];

#[derive(Default)]
pub(crate) struct State {
    /// What was measured, and the design and revision it is of.
    measured: Option<((u64, u64), Measured)>,
    /// The plate chosen, an index into [`PLATES`].
    plate: Option<usize>,
}

/// What printing asks of a design.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Measured {
    pub parts: usize,
    /// The parts whose surface has no gap.
    pub solid: usize,
    pub size: [f64; 3],
}

impl Measured {
    fn of(reply: &Value) -> Self {
        let bodies = reply.get("bodies").and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default();
        let corner = |end: &str, axis: usize| {
            reply.pointer(&format!("/total/bbox/{end}/{axis}")).and_then(Value::as_f64).filter(|value| value.is_finite()).unwrap_or_default()
        };
        Self {
            parts: bodies.len(),
            solid: bodies.iter().filter(|body| body.get("closed").and_then(Value::as_bool) == Some(true)).count(),
            size: [0, 1, 2].map(|axis| corner("max", axis) - corner("min", axis)),
        }
    }

    /// Whether the design stands on a square plate `side` wide, either way round, under a printer
    /// as high as it is wide.
    fn fits(&self, side: f64) -> bool {
        self.size.iter().all(|length| *length <= side)
    }
}

/// The design's measures, read once for each revision.
pub(crate) fn measured(app: &mut SolveApp) -> Measured {
    let key = (app.session.uid, app.session.revision);
    if let Some((of, measured)) = &app.shell.witness.make.measured
        && *of == key
    {
        return *measured;
    }
    let measured = app.session.execute("component.properties", &json!({"component": 0})).map(|reply| Measured::of(&reply)).unwrap_or_default();
    app.shell.witness.make.measured = Some((key, measured));
    measured
}

const ROW: f32 = 28.0;

/// Draw the card, in the Make stage with nothing else open.
pub(crate) fn show(app: &mut SolveApp, ctx: &egui::Context) {
    if !super::plain(app) || super::stage(app) != Stage::Make || app.dialog.is_some() || app.home.open || app.session.doc.features.is_empty() {
        return;
    }
    let measured = measured(app);
    if measured.parts == 0 {
        return;
    }
    let t = Tokens::get();
    let height = t.space_12 * 2.0 + 22.0 + ROW * 3.0 + t.space_8 + 30.0;
    let Some(rect) = super::steps::place(app, ctx, height) else { return };
    let plate = app.shell.witness.make.plate.unwrap_or(2).min(PLATES.len() - 1);
    let side = PLATES.get(plate).copied().unwrap_or(256);
    let [x, y, z] = measured.size;
    let rows = [
        (measured.solid == measured.parts, tr!("witness.make.solid"), format!("{} / {}", measured.solid, measured.parts)),
        (true, tr!("witness.make.size"), format!("{x:.0} × {y:.0} × {z:.0} mm")),
        (measured.fits(f64::from(side)), tr!("witness.make.fits"), format!("{side} × {side}")),
    ];
    let container = Container::new(ctx, Surface::Feature);
    let frame = container.frame(ctx, t.dialog_body, crate::frame::Side::Left);
    let (mut next_plate, mut print) = (false, false);
    container.area(egui::Id::unique("sc_witness_make")).order(egui::Order::Middle).fixed_pos(rect.min).fade_in(false).show(ctx, |ui| {
        let (outer, _) = ui.allocate_exact_size(rect.size(), Sense::click());
        Container::paint_frame(ui.painter(), frame.stroke(egui::Stroke::new(1.5, t.accent)), outer);
        let inner = outer.shrink(t.space_12);
        ui.painter().text(
            inner.left_top(),
            egui::Align2::LEFT_TOP,
            tr!("witness.make.title"),
            crate::ui_kit::type_face::semibold(t.font_body),
            t.text,
        );
        let mut top = inner.top() + 22.0;
        for (index, (good, label, value)) in rows.iter().enumerate() {
            let row = Rect::from_min_size(pos2(inner.left(), top), vec2(inner.width(), ROW));
            top += ROW;
            let icon = Rect::from_center_size(pos2(row.left() + 8.0, row.center().y), vec2(16.0, 16.0));
            crate::icons::paint_ink(ui.painter(), icon, if *good { "finish" } else { "status_warning" }, if *good { t.text } else { t.warning });
            let font = FontId::proportional(t.font_small);
            ui.painter().text(pos2(icon.right() + t.space_6, row.center().y), egui::Align2::LEFT_CENTER, label, font.clone(), t.text);
            ui.painter().text(row.right_center(), egui::Align2::RIGHT_CENTER, value, font, t.text_dim);
            t.secondary_hline(ui.painter(), row.x_range(), row.bottom(), t.border);
            if index == 2 {
                let response = ui.interact(row, ui.scope_id().with("witness_plate"), Sense::click());
                response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
                if response.hovered() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                next_plate = response.backing_on_hover_text(tr!("witness.make.plate_tip")).clicked();
            }
        }
        let button = Rect::from_min_max(pos2(inner.left(), top + t.space_8), inner.max);
        crate::scenario::publish_target("witness:make:print", button);
        let label = crate::ui_kit::dock::DockButton {
            key: "print",
            icon: "mesh_export",
            label: tr!("witness.make.print"),
            enabled: true,
            kind: crate::ui_kit::dock::DockKind::Primary,
            ..Default::default()
        };
        print = label.show(ui, button).clicked();
    });
    if next_plate {
        app.shell.witness.make.plate = Some((plate + 1) % PLATES.len());
    }
    if print {
        app.start("file.send_to_slicer");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_card_reads_solids_and_size_and_checks_the_plate() {
        let reply =
            json!({"bodies": [{"closed": true}, {"closed": false}], "total": {"bbox": {"min": [0.0, 0.0, 0.0], "max": [180.0, 70.0, 113.0]}}});
        let measured = Measured::of(&reply);
        assert_eq!((measured.parts, measured.solid, measured.size), (2, 1, [180.0, 70.0, 113.0]));
        assert!(measured.fits(180.0) && !measured.fits(179.0));
        assert_eq!(Measured::of(&json!({})), Measured::default());
    }
}
