//! The Finish stage's card: what each part is made of, where the light comes from, how the camera
//! looks and how big the picture is. It stands in for Render's panels, which More settings brings
//! back as they are; everything here starts Render's own commands.

use std::collections::BTreeMap;

use egui::{Align2, Color32, FontId, Pos2, Rect, Sense, Stroke, Vec2, pos2, vec2};
use serde_json::{Value, json};
use solidcraft_engine::Sel;
use cad_values::Vec3;
use cad_geom::det::DetMath as _;
use solidcraft_engine::geom::Vec3Geom as _;
use solidcraft_engine::render_lights;
use solidcraft_theme::Tokens;

use super::card::{heading, note};
use crate::SolveApp;
use crate::theme::model_color;
use crate::render_workspace::{self, Stage as Step};
use crate::ui_kit::{self, BackingTooltipExt as _};

pub(crate) const WIDTH: f32 = 292.0;

/// The materials with a ball of their own: a library look and how rough it starts. The library has
/// every other one.
const MATERIALS: [(&str, f64); 18] = [
    ("ABS - White", 0.45),
    ("ABS - Black", 0.45),
    ("ABS - Red", 0.45),
    ("ABS - Yellow", 0.45),
    ("ABS - Green", 0.45),
    ("ABS - Blue", 0.45),
    ("Aluminum - Satin", 0.3),
    ("Aluminum - Anodized Black", 0.4),
    ("Aluminum - Anodized Blue", 0.35),
    ("Steel - Satin", 0.3),
    ("Stainless Steel - Brushed", 0.35),
    ("Cast Iron", 0.7),
    ("Brass - Polished", 0.12),
    ("Copper", 0.2),
    ("Titanium", 0.4),
    ("Rubber - Black", 0.9),
    ("Glass - Clear", 0.05),
    ("Wood - Oak", 0.7),
];

/// The sizes of picture offered, by the words for what each is for.
const SIZES: [(&str, u32, u32); 4] = [("small", 1024, 768), ("screen", 1920, 1080), ("square", 1080, 1080), ("tall", 1080, 1350)];
/// The same for a picture with real light, as big as ray tracing starts with (a million pixels).
const REAL_SIZES: [(&str, u32, u32); 4] = [("small", 800, 600), ("screen", 1280, 720), ("square", 1000, 1000), ("tall", 900, 1120)];

#[derive(Default)]
pub(crate) struct State {
    /// Render's own panels are on the screen in place of the card.
    pub more: bool,
    /// Where the card is, as it was last drawn: the picture keeps clear of it.
    pub card: Option<Rect>,
    /// The parts and their looks, and the design and revision they are of.
    parts: Option<((u64, u64), Vec<Part>)>,
    /// The part the materials go to, while nothing is selected in the view.
    part: Option<String>,
    /// The library's looks with a ball here, with their colours.
    looks: Option<Vec<(String, Color32, f64)>>,
    /// What a slider or the light is dragged to, until it is let go.
    drag: BTreeMap<&'static str, f64>,
    sun: Option<Vec3>,
}

#[derive(Clone, Debug, PartialEq)]
struct Part {
    name: String,
    color: [u8; 3],
    /// The look given to it; none while it has its first colour.
    look: Option<String>,
    opacity: f64,
    /// Metal and roughness, both 0 to 1.
    metal: f64,
    rough: f64,
}

/// Whether the card stands in for Render's panels.
pub(crate) fn simple(app: &SolveApp) -> bool {
    super::plain(app) && render_workspace::active(app) && !app.shell.witness.finish.more
}

fn hex(text: &str) -> Option<[u8; 3]> {
    let digits = text.strip_prefix('#').filter(|digits| digits.len() == 6)?;
    let value = u32::from_str_radix(digits, 16).ok()?.to_be_bytes();
    Some([value[1], value[2], value[3]])
}

/// The parts of `scene` (`render.scene`) with the looks of `looks` (`appearance.list`).
fn parts_of(scene: &Value, looks: &Value) -> Vec<Part> {
    let bodies = scene.get("bodies").and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default();
    bodies
        .iter()
        .filter_map(|body| {
            let name = body.get("name")?.as_str()?.to_owned();
            let look = looks.get("bodies").and_then(|all| all.get(&name)).filter(|look| look.is_object());
            let number = |key: &str, other: f64| look.and_then(|look| look.pointer(key)).and_then(Value::as_f64).unwrap_or(other);
            let shown: Vec<u8> = body.get("color").and_then(Value::as_array).into_iter().flatten().filter_map(|c| u8::try_from(c.as_u64()?).ok()).collect();
            let color = look.and_then(|look| hex(look.get("color")?.as_str()?)).or_else(|| shown.try_into().ok()).unwrap_or([176, 186, 198]);
            Some(Part {
                color,
                look: look.and_then(|look| look.get("name")?.as_str().map(str::to_owned)),
                opacity: number("/opacity", 1.0),
                metal: number("/pbr/metallic", 0.0),
                rough: number("/pbr/roughness", 0.5),
                name,
            })
        })
        .collect()
}

fn parts(app: &mut SolveApp) -> Vec<Part> {
    let key = (app.session.uid, app.session.revision);
    if app.shell.witness.finish.parts.as_ref().is_none_or(|(of, _)| *of != key) {
        let mut ask = |id: &str| app.session.execute(id, &json!({})).unwrap_or_default();
        let parts = parts_of(&ask("render.scene"), &ask("appearance.list"));
        app.shell.witness.finish.parts = Some((key, parts));
    }
    app.shell.witness.finish.parts.as_ref().map(|(_, parts)| parts.clone()).unwrap_or_default()
}

/// The part the materials go to: the one selected in the view, else the one clicked in the list,
/// else the first.
fn current(app: &SolveApp, parts: &[Part]) -> Option<usize> {
    let of = |name: &str| parts.iter().position(|part| part.name == name);
    let selected = app.session.selection.iter().find_map(|selected| match selected {
        Sel::Body { name } => of(name),
        Sel::Face { body, .. } => of(body),
        _ => None,
    });
    selected.or_else(|| of(app.shell.witness.finish.part.as_deref()?)).or_else(|| (!parts.is_empty()).then_some(0))
}

fn refuse(app: &mut SolveApp, result: Result<(), String>) {
    if let Err(reason) = result {
        app.set_status(reason, true);
    }
}

/// Draw the card, and nothing while Render's own panels are there.
pub(crate) fn show(app: &mut SolveApp, ctx: &egui::Context) {
    if !simple(app) || app.home.open || crate::render_ui::focused(app) {
        app.shell.witness.finish.card = None;
        return;
    }
    let Some(corner) = app.shell.witness.corner else { return };
    let bottom = app.shell.content.map_or(ctx.content_rect().bottom(), |content| content.bottom());
    let most = bottom - corner.y - Tokens::get().space_8;
    let step = app.render_workspace.view.stage;
    let id = match step {
        Step::Look => "witness:finish:look",
        Step::Light => "witness:finish:light",
        Step::Frame => "witness:finish:camera",
        Step::Output => "witness:finish:picture",
    };
    let card = super::card::show(app, ctx, id, corner, WIDTH, most, |app, ui| {
        if render_workspace::result_active(app) {
            your_picture(app, ui);
        }
        match step {
            Step::Look => material(app, ui),
            Step::Light => light(app, ui),
            Step::Frame => camera(app, ui),
            Step::Output => picture(app, ui),
        }
        ui.add_space(Tokens::get().space_4);
        let more = ui_kit::button(ui, tr!("witness.finish.more"), ui_kit::Button::Normal);
        crate::scenario::publish_target("witness:finish:more", more.rect);
        if more.backing_on_hover_text(tr!("witness.finish.more_tip")).clicked() {
            app.shell.witness.finish.more = true;
        }
    });
    app.shell.witness.finish.card = Some(card);
}

/// A finished picture is in the view: the way back to the model.
fn your_picture(app: &mut SolveApp, ui: &mut egui::Ui) {
    heading(ui, tr!("witness.finish.your_picture"));
    let making = render_workspace::job_busy(app);
    note(ui, if making { tr!("witness.finish.making") } else { tr!("witness.finish.your_picture_help") });
    let back = ui_kit::button(ui, tr!("witness.finish.back"), ui_kit::Button::Normal);
    crate::scenario::publish_target("witness:finish:back", back.rect);
    if back.clicked() {
        let shown = app.run("render.result.view", json!({"view": "model"})).map(|_| ());
        refuse(app, shown);
    }
    ui.separator();
}

/// A ball of a material: lit from the upper left, sharper the smoother it is.
fn ball(painter: &egui::Painter, center: Pos2, radius: f32, color: Color32, rough: f64, toward: Vec2) {
    const RINGS: u8 = 40;
    let t = Tokens::get();
    let shade = |amount: f32| color.lerp_to_gamma(if amount < 0.0 { t.figure_black } else { t.figure_white }, amount.abs().min(1.0));
    let bright = 0.85 - 0.55 * rough as f32;
    for ring in 0..RINGS {
        let part = f32::from(ring) / f32::from(RINGS - 1);
        let inner = radius * (1.0 - part * 0.94);
        let lit = -0.5 + part * 0.62 + bright * part.powf(3.0 + 6.0 * (1.0 - rough as f32));
        painter.circle_filled(center + toward * (radius - inner) * 0.92, inner, shade(lit));
    }
    painter.circle_stroke(center, radius, Stroke::new(1.0, t.border));
}

const LIT: Vec2 = vec2(-0.45, -0.5);

fn material(app: &mut SolveApp, ui: &mut egui::Ui) {
    let t = Tokens::get();
    let parts = parts(app);
    let Some(now) = current(app, &parts) else {
        note(ui, tr!("witness.finish.no_parts"));
        return;
    };
    heading(ui, tr!("witness.panel.parts"));
    let mut picked = None;
    egui::ScrollArea::vertical().id_salt("witness_parts").max_height(228.0).show(ui, |ui| {
        for (index, part) in parts.iter().enumerate() {
            let (row, response) = ui.allocate_exact_size(vec2(ui.available_width(), 46.0), Sense::click());
            crate::scenario::publish_target(&format!("witness:part:{}", part.name), row);
            if index == now {
                ui.painter().rect(row.shrink(1.0), t.radius_md, t.selected_bg.gamma_multiply(0.5), Stroke::new(1.5, t.accent), egui::StrokeKind::Inside);
            } else if response.hovered() {
                ui.painter().rect_filled(row.shrink(1.0), t.radius_md, t.hover);
            }
            ball(ui.painter(), pos2(row.left() + 26.0, row.center().y), 15.0, model_color(part.color), part.rough, LIT);
            let left = row.left() + 52.0;
            let text = ui.painter().with_clip_rect(row.shrink(t.space_4));
            text.text(pos2(left, row.center().y - 8.0), Align2::LEFT_CENTER, &part.name, FontId::proportional(t.font_body), t.text);
            let look = part.look.as_deref().unwrap_or(tr!("witness.finish.first_color"));
            text.text(pos2(left, row.center().y + 9.0), Align2::LEFT_CENTER, look, FontId::proportional(t.font_small), t.text_dim);
            response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, index == now, &part.name));
            if response.clicked() {
                picked = Some(part.name.clone());
            }
        }
    });
    if let Some(name) = picked {
        app.shell.witness.finish.part = Some(name.clone());
        let chosen = app.run("select.set", json!({"items": [{"type": "body", "name": name}]})).map(|_| ());
        refuse(app, chosen);
    }
    let Some(part) = parts.get(now).cloned() else { return };
    heading(ui, tr!("witness.finish.material"));
    if let Some((look, rough)) = swatches(app, ui, &part) {
        // Full metal is black under the fixed studio light, which has nothing to reflect.
        give(app, &part, json!({"appearance": look}), 0.0, rough);
    }
    ui_kit::row(ui, tr!("witness.finish.color"), |ui| {
        let mut color = part.color;
        let response = ui_kit::color_field(ui, &mut color);
        crate::scenario::publish_target("witness:finish:color", response.rect);
        if color != part.color {
            let [r, g, b] = color;
            give(app, &part, json!({"color": format!("#{r:02x}{g:02x}{b:02x}")}), part.metal, part.rough);
        }
    });
    if part.opacity < 1.0 {
        note(ui, tr!("witness.finish.glass"));
        return;
    }
    let [r, g, b] = part.color;
    let same = json!({"color": format!("#{r:02x}{g:02x}{b:02x}"), "name": part.look.clone().unwrap_or_else(|| "Custom".into())});
    if let Some(shine) = percent(app, ui, "shine", tr!("witness.finish.shine"), 1.0 - part.rough) {
        give(app, &part, same, part.metal, 1.0 - shine);
    }
}

/// The balls of the materials. Returns the one clicked.
fn swatches(app: &mut SolveApp, ui: &mut egui::Ui, part: &Part) -> Option<(String, f64)> {
    const COLUMNS: usize = 6;
    let t = Tokens::get();
    if app.shell.witness.finish.looks.is_none() {
        let library = app.session.execute("appearance.library", &json!({})).unwrap_or_default();
        let colors: BTreeMap<&str, [u8; 3]> = library
            .get("appearances")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|look| Some((look.get("name")?.as_str()?, hex(look.get("color")?.as_str()?)?)))
            .collect();
        let looks = MATERIALS
            .iter()
            .filter_map(|(name, rough)| colors.get(name).map(|color| ((*name).to_owned(), model_color(*color), *rough)));
        app.shell.witness.finish.looks = Some(looks.collect());
    }
    let looks = app.shell.witness.finish.looks.clone().unwrap_or_default();
    let mut chosen = None;
    let side = ui.available_width() / COLUMNS as f32;
    for line in looks.chunks(COLUMNS) {
        let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), side - 4.0), Sense::hover());
        for (index, (name, color, rough)) in line.iter().enumerate() {
            let at = Rect::from_min_size(pos2(row.left() + side * index as f32, row.top()), vec2(side, row.height()));
            crate::scenario::publish_target(&format!("witness:material:{name}"), at);
            let response = ui.interact(at, ui.scope_id().with(("witness_material", name)), Sense::click());
            let radius = row.height() / 2.0 - 5.0;
            ball(ui.painter(), at.center(), radius, *color, *rough, LIT);
            let on = part.look.as_deref() == Some(name);
            if on || response.hovered() {
                ui.painter().circle_stroke(at.center(), radius + 3.0, Stroke::new(1.5, if on { t.accent } else { t.text_dim }));
            }
            response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, name));
            if response.backing_on_hover_text(name).clicked() {
                chosen = Some((name.clone(), *rough));
            }
        }
    }
    chosen
}

fn give(app: &mut SolveApp, part: &Part, mut look: Value, metal: f64, rough: f64) {
    look["bodies"] = json!([part.name]);
    let clear = look.get("appearance").and_then(Value::as_str).is_some_and(|name| name.starts_with("Glass"));
    if !clear {
        look["pbr"] = json!({"metallic": metal.clamp(0.0, 1.0), "roughness": rough.clamp(0.045, 1.0), "dielectric_ior": 1.5});
    }
    let given = app.run("appearance.assign", look).map(|_| ());
    refuse(app, given);
}

/// A slider from 0 to 100 %. Returns the new value, 0 to 1, when it is let go.
fn percent(app: &mut SolveApp, ui: &mut egui::Ui, key: &'static str, label: &str, value: f64) -> Option<f64> {
    slider(app, ui, key, label, value * 100.0, 0.0..=100.0, |v| format!("{v:.0} %")).map(|v| v / 100.0)
}

fn slider(
    app: &mut SolveApp,
    ui: &mut egui::Ui,
    key: &'static str,
    label: &str,
    value: f64,
    range: std::ops::RangeInclusive<f64>,
    format: fn(f64) -> String,
) -> Option<f64> {
    heading(ui, label);
    let mut shown = app.shell.witness.finish.drag.get(key).copied().unwrap_or(value);
    let response = ui_kit::slider(ui, &mut shown, range, ui_kit::Slider { format, ..Default::default() });
    crate::scenario::publish_target(&format!("witness:finish:{key}"), response.rect);
    if response.drag_stopped() || (response.changed() && !response.dragged()) {
        app.shell.witness.finish.drag.remove(key);
        return Some(shown);
    }
    if response.dragged() {
        app.shell.witness.finish.drag.insert(key, shown);
    }
    None
}

/// The brightness of a light, 0 to 1, over ten stops.
fn brightness(intensity: f64) -> f64 {
    ((intensity.max(1e-9).det_log2() + 4.0) / 10.0).clamp(0.0, 1.0)
}

fn stops(brightness: f64) -> f64 {
    brightness * 10.0 - 4.0
}

/// The direction of a point on the light ball, seen from the front: right, up and toward the eye.
fn on_ball(at: Vec2) -> [f64; 3] {
    let at = if at.length() > 1.0 { at.normalized() } else { at };
    [f64::from(at.x), f64::from(-at.y), f64::from((1.0 - at.length_sq()).max(0.0).sqrt())]
}

fn light(app: &mut SolveApp, ui: &mut egui::Ui) {
    let t = Tokens::get();
    let lights = render_workspace::lights(app);
    let Some(key) = lights.first().cloned() else {
        note(ui, tr!("witness.finish.no_light"));
        return;
    };
    heading(ui, tr!("witness.finish.light"));
    let (azimuth, elevation, _) = render_lights::position(&key, [0.0; 3], 100.0);
    let (a, e) = (azimuth.to_radians(), elevation.to_radians());
    let saved = Vec3::new(e.det_cos() * a.det_cos(), e.det_cos() * a.det_sin(), e.det_sin());
    let toward = app.shell.witness.finish.sun.unwrap_or(saved);
    let back = app.cam.back();
    let right = app.cam.up_dir().cross(back).normalized().unwrap_or(Vec3::X);
    let up = back.cross(right);

    let (area, _) = ui.allocate_exact_size(vec2(ui.available_width(), 150.0), Sense::hover());
    let radius = 62.0;
    let center = area.center();
    let at = Rect::from_center_size(center, Vec2::splat(radius * 2.0 + 16.0));
    crate::scenario::publish_target("witness:finish:sun", at);
    let response = ui.interact(at, ui.scope_id().with("witness_sun"), Sense::click_and_drag());
    let flat = vec2(toward.dot(right) as f32, -toward.dot(up) as f32);
    let behind = toward.dot(back) < 0.0;
    ball(ui.painter(), center, radius, t.figure_white.lerp_to_gamma(t.figure_black, if behind { 0.53 } else { 0.23 }), 0.6, flat * if behind { 0.4 } else { 1.0 });
    // The equator, so that the ball reads as one.
    let ring: Vec<Pos2> = (0..=48_u8)
        .map(|step| {
            let turn = f32::from(step) / 48.0 * std::f32::consts::TAU;
            center + vec2(turn.cos() * radius, turn.sin() * radius * 0.28)
        })
        .collect();
    ui.painter().extend(egui::Shape::dashed_line(&ring, Stroke::new(1.0, t.figure_black.gamma_multiply(0.35)), 1.5, 4.0));
    let sun = center + flat * radius;
    ui.painter().circle(sun, 8.0, if behind { t.panel } else { t.accent }, Stroke::new(2.0, if behind { t.accent } else { t.figure_white }));
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Slider, true, tr!("witness.finish.light")));
    if response.hovered() || response.dragged() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
    }
    let pointer = response.interact_pointer_pos().filter(|_| response.dragged() || response.clicked());
    if let Some(pointer) = pointer {
        let [x, y, z] = on_ball((pointer - center) / radius);
        app.shell.witness.finish.sun = Some(right * x + up * y + back * z);
    }
    let mut change = None;
    if (response.drag_stopped() || response.clicked())
        && let Some(sun) = app.shell.witness.finish.sun.take()
    {
        change = Some(json!({"azimuth_deg": sun.y.det_atan2(sun.x).to_degrees(), "elevation_deg": sun.z.clamp(-1.0, 1.0).det_asin().to_degrees()}));
    }
    note(ui, tr!("witness.finish.sun_help"));
    if let Some(value) = percent(app, ui, "bright", tr!("witness.finish.bright"), brightness(key.intensity)) {
        change = Some(json!({"intensity_ev": stops(value)}));
    }
    let warmth = render_lights::colour_temperature(key.colour).clamp(2000.0, 10000.0);
    if let Some(value) = slider(app, ui, "warmth", tr!("witness.finish.warmth"), warmth, 2000.0..=10000.0, |v| format!("{v:.0} K")) {
        change = Some(json!({"temperature_k": value}));
    }
    if let Some(set) = change {
        let changed = render_workspace::change_light(app, &key.id, set);
        refuse(app, changed);
    }
}

fn camera(app: &mut SolveApp, ui: &mut egui::Ui) {
    heading(ui, tr!("witness.finish.look_from"));
    let views = [
        ("view.home", "witness.finish.corner"),
        ("view.front", "witness.finish.front"),
        ("view.right", "witness.finish.side"),
        ("view.top", "witness.finish.top"),
    ];
    ui.horizontal_wrapped(|ui| {
        for (id, label) in views {
            let response = ui_kit::button(ui, app.tr_by_id(label), ui_kit::Button::Normal);
            crate::scenario::publish_target(&format!("witness:finish:{id}"), response.rect);
            if response.clicked() {
                app.start(id);
            }
        }
    });
    heading(ui, tr!("witness.finish.lens"));
    let mut lens = usize::from(app.cam.fov <= 0.0);
    let labels = [tr!("witness.finish.lens_eye"), tr!("witness.finish.lens_flat")];
    if ui_kit::segmented(ui, &mut lens, &labels, ui_kit::Segments { targets: &["witness:finish:eye", "witness:finish:flat"], ..Default::default() }) {
        let set = render_workspace::stage_projection(app, lens == 0);
        refuse(app, set);
    }
    note(ui, tr!("witness.finish.lens_help"));
    let fit = ui_kit::button(ui, tr!("witness.finish.fit"), ui_kit::Button::Normal);
    crate::scenario::publish_target("witness:finish:fit", fit.rect);
    if fit.clicked() {
        let fitted = render_workspace::fit_picture(app);
        refuse(app, fitted);
    }
}

fn picture(app: &mut SolveApp, ui: &mut egui::Ui) {
    let t = Tokens::get();
    heading(ui, tr!("witness.finish.size"));
    let now = render_workspace::picture_size(app);
    let sizes = if render_workspace::real_light(app) { REAL_SIZES } else { SIZES };
    for (key, width, height) in sizes {
        let (row, response) = ui.allocate_exact_size(vec2(ui.available_width(), 34.0), Sense::click());
        crate::scenario::publish_target(&format!("witness:finish:size:{key}"), row);
        let on = now == (width, height);
        if on {
            ui.painter().rect(row.shrink(1.0), t.radius_md, t.selected_bg.gamma_multiply(0.5), Stroke::new(1.5, t.accent), egui::StrokeKind::Inside);
        } else if response.hovered() {
            ui.painter().rect_filled(row.shrink(1.0), t.radius_md, t.hover);
        }
        // The shape of the picture, drawn to scale.
        let scale = 18.0 / width.max(height) as f32;
        let sheet = Rect::from_center_size(pos2(row.left() + 22.0, row.center().y), vec2(width as f32, height as f32) * scale);
        ui.painter().rect_stroke(sheet, 1.0, Stroke::new(1.5, if on { t.accent } else { t.text }), egui::StrokeKind::Inside);
        let label = app.tr_by_id(&format!("witness.finish.size.{key}")).to_owned();
        ui.painter().text(pos2(row.left() + 44.0, row.center().y), Align2::LEFT_CENTER, &label, FontId::proportional(t.font_body), t.text);
        ui.painter().text(
            pos2(row.right() - t.space_8, row.center().y),
            Align2::RIGHT_CENTER,
            format!("{width} × {height}"),
            FontId::proportional(t.font_small),
            t.text_dim,
        );
        response.widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, true, on, &label));
        if response.clicked() {
            let set = render_workspace::set_picture_size(app, width, height);
            refuse(app, set);
        }
    }
    heading(ui, tr!("witness.finish.kind"));
    let mut real = usize::from(render_workspace::real_light(app));
    let labels = [tr!("witness.finish.quick"), tr!("witness.finish.real")];
    let available = real == 1 || render_workspace::real_light_available(app);
    let options = ui_kit::Segments { targets: &["witness:finish:quick", "witness:finish:real"], enabled: &[true, available], ..Default::default() };
    if ui_kit::segmented(ui, &mut real, &labels, options) {
        // The picture keeps its shape; what it is made with sets how big it can be.
        let (was, will) = if real == 1 { (SIZES, REAL_SIZES) } else { (REAL_SIZES, SIZES) };
        let shape = was.iter().position(|(_, width, height)| (*width, *height) == now).unwrap_or(1);
        render_workspace::set_real_light(app, real == 1);
        if let Some((_, width, height)) = will.get(shape) {
            let set = render_workspace::set_picture_size(app, *width, *height);
            refuse(app, set);
        }
    }
    if real == 1 {
        note(ui, tr!("witness.finish.real_help"));
        render_workspace::quality(app, ui);
    } else {
        note(ui, tr!("witness.finish.quick_help"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_part_shows_the_look_given_to_it() {
        let scene = json!({"bodies": [{"name": "Plate", "color": [10, 20, 30]}, {"name": "Knob", "color": [1, 2, 3]}]});
        let looks = json!({"bodies": {"Knob": {"name": "ABS - Red", "color": "#c42828", "opacity": 1.0, "pbr": {"metallic": 0.2, "roughness": 0.3}}}});
        let parts = parts_of(&scene, &looks);
        assert_eq!(parts[0].color, [10, 20, 30]);
        assert_eq!((parts[0].look.as_deref(), parts[0].rough), (None, 0.5));
        assert_eq!(parts[1].color, [0xc4, 0x28, 0x28]);
        assert_eq!((parts[1].look.as_deref(), parts[1].metal, parts[1].rough), (Some("ABS - Red"), 0.2, 0.3));
        assert!(parts_of(&Value::Null, &Value::Null).is_empty());
    }

    #[test]
    fn brightness_and_stops_are_the_same_scale() {
        for value in [0.0, 0.25, 0.5, 1.0] {
            assert!((brightness(stops(value).det_exp2()) - value).abs() < 1e-9);
        }
        let [x, y, z] = on_ball(vec2(3.0, 0.0));
        assert!((x - 1.0).abs() < 1e-6 && y.abs() < 1e-6 && z.abs() < 1e-3, "past the ball's edge is its edge");
    }

    /// Render's panels are away while the card is there, and back with More settings.
    #[test]
    fn the_card_stands_in_for_renders_panels() {
        let mut h = crate::scenario::Harness::new();
        h.app.run("view.layout", json!({"mode": "witness"})).unwrap();
        h.app.run("solid.box", json!({"length": 20, "width": 20, "height": 10, "body_name": "Plate"})).unwrap();
        render_workspace::enter(&mut h.app, true).unwrap();
        h.frames(6);
        let shown = |app: &SolveApp| app.universal_panel_frame().is_some_and(|f| f.layout.sections.iter().any(|s| s.instance.0.starts_with("render-")));
        assert!(h.app.shell.witness.finish.card.is_some() && !shown(&h.app));
        assert_eq!(parts(&mut h.app).len(), 1);
        h.app.shell.witness.finish.more = true;
        h.frames(6);
        assert!(h.app.shell.witness.finish.card.is_none() && shown(&h.app));
    }
}
