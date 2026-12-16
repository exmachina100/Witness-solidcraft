//! The bar at the bottom of the view: what is in the hand, the tools or the choices that go with it,
//! and how to finish. A line above it says what to do next.

use egui::{Rect, Sense, pos2, vec2};
use serde_json::json;
use solidcraft_engine::Sel;
use solidcraft_theme::Tokens;

use super::{Stage, plain, stage, steps};
use crate::SolveApp;
use crate::dialogs::{Dialog, Kind};
use crate::ui_kit::BackingTooltipExt as _;
use crate::ui_kit::dock::{self, DockButton, DockKind};
use crate::ui_kit::{Action, Container, Item, Surface};

/// The most tools the bar shows; the rest are one click away in its menu.
const MOST_TOOLS: usize = 8;
const HAND_PADDING: f32 = 5.0;
/// The room round the line between two groups of the bar.
const RULE: f32 = 13.0;
/// The gap between the bar and the line of help above it.
const HINT_GAP: f32 = 8.0;

/// The first tools of an empty design.
const START: &[&str] = &["sketch.create", "solid.box", "solid.cylinder", "solid.sphere", "file.insert_step", "file.insert_mesh", "canvas.insert"];
const SHAPE: &[&str] =
    &["sketch.create", "solid.extrude", "solid.revolve", "solid.hole", "solid.fillet", "solid.shell", "solid.combine", "solid.move"];
const DRAW: &[&str] = &[
    "sketch.line",
    "sketch.rectangle.two_point",
    "sketch.circle.center",
    "sketch.arc.three_point",
    "sketch.dimension",
    "sketch.trim",
    "sketch.offset",
    "sketch.mirror",
];
const ASSEMBLE: &[&str] = &[
    "component.insert_design",
    "component.create",
    "parts.library",
    "joint.create",
    "joint.drive",
    "explode.create",
    "motion.study",
    "inspect.interference",
];
const MAKE: &[&str] =
    &["file.send_to_slicer", "file.save_mesh", "file.export", "drawing.create", "sheet.flat_pattern", "inspect.overhang", "assembly.bom"];
/// The order in which the tools that take the selection are offered; the others follow in the
/// ribbon's order.
const FIRST: &[&str] = &[
    "solid.press_pull",
    "solid.extrude",
    "solid.fillet",
    "solid.chamfer",
    "solid.revolve",
    "solid.shell",
    "solid.hole",
    "sketch.create",
    "solid.move",
    "joint.create",
    "solid.combine",
    "solid.mirror",
    "solid.draft",
    "solid.thread",
    "sketch.dimension",
    "appearance.assign",
    "inspect.measure",
];

/// The plain name of a command, where the layout has one. The command's own name stays below it.
pub(crate) fn plain_name(id: &str) -> Option<&'static str> {
    Some(match id {
        "sketch.create" => tr!("witness.tool.draw"),
        "solid.extrude" => tr!("witness.tool.pull_up"),
        "solid.press_pull" => tr!("witness.tool.push_pull"),
        "solid.revolve" => tr!("witness.tool.spin"),
        "solid.hole" => tr!("witness.tool.drill"),
        "solid.fillet" => tr!("witness.tool.round"),
        "solid.chamfer" => tr!("witness.tool.bevel"),
        "solid.shell" => tr!("witness.tool.hollow"),
        "solid.combine" => tr!("witness.tool.join"),
        "solid.move" => tr!("witness.tool.move"),
        "solid.draft" => tr!("witness.tool.taper"),
        "sketch.dimension" => tr!("witness.tool.size"),
        "sketch.rectangle.two_point" => tr!("witness.tool.rectangle"),
        "sketch.circle.center" => tr!("witness.tool.circle"),
        "sketch.arc.three_point" => tr!("witness.tool.arc"),
        "joint.create" => tr!("witness.tool.connect"),
        "joint.drive" => tr!("witness.tool.try_motion"),
        "explode.create" => tr!("witness.tool.explode"),
        "motion.study" => tr!("witness.tool.animate"),
        "inspect.interference" => tr!("witness.tool.find_clashes"),
        "component.insert_design" => tr!("witness.tool.add_part"),
        "component.create" => tr!("witness.tool.new_part"),
        "parts.library" => tr!("witness.tool.screws"),
        "file.send_to_slicer" => tr!("witness.tool.print"),
        "file.save_mesh" => tr!("witness.tool.mesh_file"),
        "file.export" => tr!("witness.tool.cad_file"),
        "drawing.create" => tr!("witness.tool.drawing"),
        "sheet.flat_pattern" => tr!("witness.tool.unfold"),
        "inspect.overhang" => tr!("witness.tool.check_print"),
        "assembly.bom" => tr!("witness.tool.parts_list"),
        "file.insert_step" => tr!("witness.tool.open_cad"),
        "file.insert_mesh" => tr!("witness.tool.open_mesh"),
        "canvas.insert" => tr!("witness.tool.photo"),
        "appearance.assign" => tr!("witness.tool.material"),
        _ => return None,
    })
}

/// What the bar shows.
#[derive(Default)]
struct Hand {
    chip: Option<Chip>,
    /// The ways the running command can work.
    choices: Vec<Choice>,
    tools: Vec<Item>,
    /// More tools take the selection than the bar shows.
    more: bool,
    answers: Vec<(Answer, String, bool)>,
    /// What to do next, in one line.
    hint: String,
}

/// What is in the hand: the selection, or what runs.
struct Chip {
    icon: String,
    label: String,
    hint: String,
    /// A click puts the selection down.
    clears: bool,
}

impl Chip {
    fn new(icon: &str, label: impl Into<String>, hint: impl Into<String>) -> Self {
        Self { icon: icon.into(), label: label.into(), hint: hint.into(), clears: false }
    }
}

/// One way the running command can work.
#[derive(Clone, Debug)]
struct Choice {
    key: &'static str,
    icon: &'static str,
    label: &'static str,
    selected: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Answer {
    /// The open dialog's own buttons.
    Dialog(Action),
    /// Put the sketch tool down, with what it drew.
    FinishTool,
    FinishSketch,
    CancelSketch,
    /// Finish the sketch and extrude it.
    PullUp,
    Render,
    StopRender,
    SavePicture,
}

impl Answer {
    fn key(self) -> &'static str {
        match self {
            Self::Dialog(Action::Ok) | Self::FinishTool => "done",
            Self::FinishSketch => "finish",
            Self::PullUp => "pull_up",
            Self::Render => "render",
            Self::SavePicture => "save_picture",
            _ => "cancel",
        }
    }
    fn primary(self) -> bool {
        matches!(self, Self::Dialog(Action::Ok) | Self::FinishTool | Self::PullUp | Self::Render)
    }
    fn icon(self) -> &'static str {
        match self {
            Self::PullUp => "extrude",
            Self::Render => "camera",
            Self::SavePicture => "save",
            _ if self.primary() => "finish",
            _ => "",
        }
    }
}

fn items_of(app: &SolveApp, ids: &[&str]) -> Vec<Item> {
    ids.iter()
        .filter_map(|id| solidcraft_engine::find_command(id))
        .filter(|spec| spec.planned.is_none())
        .map(|spec| {
            let mut item = crate::context_menu::cmd(app, spec.id, spec.label);
            item.tip = spec.info(&app.session).disabled_reason;
            item
        })
        .collect()
}

/// What is selected, in words: "Edges: 3".
fn selection_words(selection: &[Sel]) -> Option<String> {
    let first = selection.first()?;
    let count = selection.len().to_string();
    let same = selection.iter().all(|sel| std::mem::discriminant(sel) == std::mem::discriminant(first));
    Some(match first {
        Sel::Face { .. } if same => tr!("witness.selected.faces", count = &count),
        Sel::Edge { .. } if same => tr!("witness.selected.edges", count = &count),
        Sel::Body { .. } if same => tr!("witness.selected.bodies", count = &count),
        Sel::Occurrence { .. } if same => tr!("witness.selected.parts", count = &count),
        Sel::SketchCurve { .. } if same => tr!("witness.selected.lines", count = &count),
        Sel::SketchPoint { .. } if same => tr!("witness.selected.points", count = &count),
        Sel::Profile { .. } if same => tr!("witness.selected.areas", count = &count),
        _ => tr!("witness.selected.items", count = &count),
    })
}

/// The tools of the stage the user is in, with nothing selected.
fn stage_tools(app: &SolveApp) -> &'static [&'static str] {
    match stage(app) {
        Stage::Draw => DRAW,
        Stage::Assemble => ASSEMBLE,
        Stage::Make => MAKE,
        Stage::Finish => &[],
        _ if app.session.doc.features.is_empty() => START,
        _ => SHAPE,
    }
}

/// The ways the open command can work that are worth a button: how it meets the parts that are
/// there, how an edge is finished, how a joint moves.
fn choices(dialog: &Dialog) -> Vec<Choice> {
    const OPERATIONS: [(&str, &str); 4] = [("new", "body"), ("join", "combine"), ("cut", "cut"), ("intersect", "intersect")];
    let list = |now: usize, all: &[(usize, &'static str, &'static str, &'static str)]| {
        all.iter().map(|&(index, key, icon, label)| Choice { key, icon, label, selected: index == now }).collect()
    };
    match &dialog.kind {
        Kind::Extrude { operation, .. } | Kind::Revolve { operation, .. } | Kind::Primitive { operation, .. } => {
            let labels = [tr!("witness.choice.new"), tr!("witness.choice.add"), tr!("witness.choice.cut"), tr!("witness.choice.overlap")];
            OPERATIONS
                .into_iter()
                .zip(labels)
                .enumerate()
                .map(|(index, ((key, icon), label))| Choice { key, icon, label, selected: index == *operation })
                .collect()
        }
        Kind::Fillet { chamfer, .. } if dialog.editing.is_none() => {
            list(usize::from(*chamfer), &[(0, "round", "fillet", tr!("witness.choice.round")), (1, "flat", "chamfer", tr!("witness.choice.flat"))])
        }
        Kind::Assembly(crate::dialogs_assembly::Asm::Joint(joint)) => list(
            joint.kind,
            &[
                (0, "rigid", "rigid_group", tr!("witness.choice.fixed")),
                (1, "revolute", "revolve", tr!("witness.choice.turns")),
                (2, "slider", "move", tr!("witness.choice.slides")),
                (6, "ball", "sphere", tr!("witness.choice.ball")),
            ],
        ),
        _ => Vec::new(),
    }
}

/// Take the choice `key`, as the dialog's own box does.
fn choose(dialog: &mut Dialog, key: &str) {
    match &mut dialog.kind {
        Kind::Extrude { operation, auto_op, .. } => {
            if let Some(index) = crate::dialogs::OPS.iter().position(|op| *op == key) {
                (*operation, *auto_op) = (index, false);
            }
        }
        Kind::Revolve { operation, .. } | Kind::Primitive { operation, .. } => {
            if let Some(index) = crate::dialogs::OPS.iter().position(|op| *op == key) {
                *operation = index;
            }
        }
        Kind::Fillet { chamfer, .. } => *chamfer = key == "flat",
        Kind::Assembly(crate::dialogs_assembly::Asm::Joint(joint)) => {
            if let Some(index) = crate::dialogs_assembly::TYPES.iter().position(|kind| *kind == key) {
                joint.select_kind(index);
            }
        }
        _ => {}
    }
}

fn dialog_hand(app: &SolveApp, dialog: &Dialog) -> Option<Hand> {
    if !crate::dialogs::corner_confirms(dialog) {
        return None;
    }
    let (ok, cancel) = crate::dialogs::action_labels(&dialog.kind);
    if matches!(dialog.kind, Kind::Sketch) {
        return Some(Hand {
            chip: Some(Chip::new("sketch", tr!("witness.tool.draw"), tr!("witness.step", number = &steps::number(app).0.to_string()))),
            answers: vec![(Answer::Dialog(Action::Cancel), solidcraft_ui_text::tr_label(cancel).to_owned(), true)],
            hint: tr!("witness.hint.plane").to_owned(),
            ..Default::default()
        });
    }
    let title = solidcraft_ui_text::tr_label(crate::dialogs::title_of(dialog));
    let title = if title.chars().any(char::is_lowercase) { title.to_owned() } else { crate::workspace::word_cased(title) };
    let command = app.last_command.as_ref().and_then(|(id, _)| solidcraft_engine::find_command(id)).filter(|_| dialog.editing.is_none());
    let feature = dialog.editing.and_then(|(id, _)| app.session.doc.feature(id));
    let (number, count) = steps::number(app);
    let makes_step = command.is_some_and(|spec| spec.id.starts_with("solid.")) || feature.is_some();
    let hint = if !makes_step {
        String::new()
    } else if feature.is_some() {
        tr!("witness.step_of", number = &number.to_string(), count = &count.to_string())
    } else {
        tr!("witness.step", number = &number.to_string())
    };
    let label = feature.map(|feature| crate::i18n::tr_name(&feature.name)).or_else(|| Some(plain_name(command?.id)?.to_owned())).unwrap_or(title);
    let icon = command.map_or("edit", |spec| spec.icon);
    let mut answers = vec![(Answer::Dialog(Action::Cancel), solidcraft_ui_text::tr_label(cancel).to_owned(), true)];
    if !ok.is_empty() {
        let label = match ok {
            "OK" if feature.is_some() => tr!("witness.update"),
            "OK" => tr!("witness.done"),
            other => solidcraft_ui_text::tr_label(other),
        };
        answers.push((Answer::Dialog(Action::Ok), label.to_owned(), app.viewport.corner_ok));
    }
    let waits = dialog.inputs.get(dialog.active).filter(|input| input.items.is_empty());
    let later = count.saturating_sub(number);
    let hint_line = if feature.is_some() && later > 0 {
        tr!("witness.hint.change", count = &later.to_string())
    } else if let Some(input) = waits {
        tr!("witness.hint.select", what = solidcraft_ui_text::tr_label(input.label))
    } else if app.viewport.corner_ok {
        tr!("witness.hint.value").to_owned()
    } else {
        String::new()
    };
    Some(Hand { chip: Some(Chip::new(icon, label, hint)), choices: choices(dialog), answers, hint: hint_line, ..Default::default() })
}

fn sketch_hand(app: &SolveApp) -> Hand {
    let enabled = |id: &str| solidcraft_engine::find_command(id).is_some_and(|spec| spec.info(&app.session).enabled);
    let feature = app.session.active_sketch.and_then(|id| app.session.doc.features.iter().position(|feature| feature.id == id));
    let name = feature.and_then(|at| app.session.doc.features.get(at)).map_or_else(String::new, |feature| crate::i18n::tr_name(&feature.name));
    let step = tr!("witness.step", number = &feature.map_or(1, |at| at + 1).to_string());
    let mut answers = vec![
        (Answer::CancelSketch, solidcraft_ui_text::tr_label("Cancel").to_owned(), enabled("sketch.cancel")),
        (Answer::FinishSketch, tr!("witness.finish_drawing").to_owned(), enabled("sketch.finish")),
    ];
    // A sheet's sketch makes no solid.
    if !crate::workspace::sheet_scope(app) {
        answers.push((Answer::PullUp, tr!("witness.tool.pull_up").to_owned(), enabled("sketch.finish")));
    }
    Hand {
        chip: Some(Chip::new("sketch", name, step)),
        tools: items_of(app, DRAW),
        answers,
        hint: tr!("witness.hint.draw").to_owned(),
        ..Default::default()
    }
}

/// The Finish stage: Render's four steps, and the picture.
fn finish_hand(app: &SolveApp) -> Hand {
    use crate::render_workspace::Stage as Step;
    let now = app.render_workspace.view.stage;
    let more = app.shell.witness.finish.more;
    let choice = |step: Step, icon, label| Choice { key: step.key(), icon, label, selected: now == step };
    let busy = crate::render_workspace::job_busy(app);
    let ready = |id: &str| crate::render_workspace::job_ready(app, id).is_ok();
    let mut answers = vec![(Answer::SavePicture, tr!("witness.save_picture").to_owned(), ready("render.export"))];
    answers.push(if busy {
        (Answer::StopRender, solidcraft_ui_text::tr_label("Cancel").to_owned(), true)
    } else {
        (Answer::Render, tr!("witness.make_picture").to_owned(), ready("render.start"))
    });
    Hand {
        chip: Some(
            selection_chip(app).unwrap_or_else(|| Chip::new("body", crate::i18n::tr_name(&app.session.doc.name), tr!("witness.finish_nothing"))),
        ),
        choices: vec![
            choice(Step::Look, "appearance", tr!("witness.finish.material")),
            choice(Step::Light, "render_sun", tr!("witness.finish.light")),
            choice(Step::Frame, "camera", tr!("witness.finish.camera")),
            choice(Step::Output, "render_output_size", tr!("witness.finish.picture")),
        ]
        .into_iter()
        // Render's own panels are there: the way back to the card.
        .chain(more.then_some(Choice { key: SIMPLE, icon: "params", label: tr!("witness.finish.simple"), selected: false }))
        .collect(),
        answers,
        hint: match now {
            Step::Look => tr!("witness.hint.material"),
            Step::Light => tr!("witness.hint.light"),
            Step::Frame => tr!("witness.hint.camera"),
            Step::Output => tr!("witness.hint.picture"),
        }
        .to_owned(),
        ..Default::default()
    }
}

fn selection_chip(app: &SolveApp) -> Option<Chip> {
    let label = selection_words(&app.session.selection)?;
    Some(Chip { clears: true, ..Chip::new("close", label, tr!("witness.clear_selection")) })
}

fn hand_of(app: &SolveApp) -> Option<Hand> {
    if let Some(dialog) = &app.dialog {
        return dialog_hand(app, dialog);
    }
    if crate::render_workspace::active(app) {
        return Some(finish_hand(app));
    }
    let sketching = app.session.active_sketch.is_some();
    if let Some(tool) = &app.tool {
        let spec = solidcraft_engine::find_command(tool.cmd);
        let name = spec.map_or_else(String::new, |spec| {
            plain_name(spec.id).map_or_else(|| solidcraft_ui_text::tr_command(spec.id, spec.label).to_owned(), str::to_owned)
        });
        return Some(Hand {
            chip: Some(Chip::new(spec.map_or("edit", |spec| spec.icon), name, tr!("witness.running"))),
            tools: if sketching { items_of(app, DRAW) } else { Vec::new() },
            answers: vec![(Answer::FinishTool, tr!("witness.done").to_owned(), true)],
            ..Default::default()
        });
    }
    let mut hand = if sketching { sketch_hand(app) } else { Hand::default() };
    if let Some(chip) = selection_chip(app) {
        let mut tools = crate::quick_menu::fitting(app);
        tools.sort_by_key(|item| FIRST.iter().position(|id| *id == item.id).unwrap_or(FIRST.len()));
        hand.hint = if tools.is_empty() { String::new() } else { tr!("witness.hint.selection").to_owned() };
        if tools.is_empty() {
            // Nothing takes just this: the tools of the stage stay, and ask for what they need.
            tools = items_of(app, stage_tools(app));
        }
        hand.more = tools.len() > MOST_TOOLS;
        tools.truncate(MOST_TOOLS);
        (hand.chip, hand.tools) = (Some(chip), tools);
        return Some(hand);
    }
    if !sketching {
        hand.tools = items_of(app, stage_tools(app));
        hand.hint = match stage(app) {
            Stage::Assemble => tr!("witness.hint.assemble"),
            Stage::Make => tr!("witness.hint.make"),
            Stage::Shape if app.session.doc.features.is_empty() => tr!("witness.hint.start"),
            Stage::Shape => tr!("witness.hint.shape"),
            _ => "",
        }
        .to_owned();
    }
    Some(hand)
}

/// The choice that brings the Finish card back.
const SIMPLE: &str = "simple";

/// What the window titled `title` is called: the plain name of its command, with the CAD name
/// behind it.
pub(crate) fn window_name(title: &str) -> Option<String> {
    [SHAPE, DRAW, ASSEMBLE, MAKE, START, FIRST].into_iter().flatten().find_map(|id| {
        let spec = solidcraft_engine::find_command(id).filter(|spec| spec.label.eq_ignore_ascii_case(title))?;
        let (plain, name) = (plain_name(spec.id)?, solidcraft_ui_text::tr_command(spec.id, spec.label));
        Some(if plain.eq_ignore_ascii_case(name) { plain.to_owned() } else { format!("{plain} ({name})") })
    })
}

/// What a click on the bar asks for.
enum Asked {
    Clear,
    Choose(&'static str),
    Start(Item, Rect),
    More(Rect),
    Search(Rect),
    Answer(Answer),
}

/// Draw the bar, and start or answer what is clicked. Before `dialogs::show`: an answer is for the
/// dialog of this frame, as the view's corner pair is.
pub(crate) fn show(app: &mut SolveApp, ctx: &egui::Context) {
    app.shell.witness.hand = None;
    super::finish::show(app, ctx);
    super::sizes::show(app, ctx);
    if !plain(app) || app.home.open {
        return;
    }
    if let Some(window) = app.viewport.dialog_rect.filter(|_| app.dialog.is_some()) {
        app.shell.witness.steps.window = window.height();
    }
    super::make::show(app, ctx);
    let (Some(hand), Some(content)) = (hand_of(app), app.shell.content) else { return };
    let t = Tokens::get();
    // The free space without the bar itself: it was set aside above.
    let Ok(region) = crate::viewport::control_region(app, content) else { return };
    let free = crate::shell::workspace_content(app, content);
    let chip = hand.chip.as_ref().map(|chip| DockButton {
        key: "chip",
        icon: &chip.icon,
        label: &chip.label,
        hint: &chip.hint,
        enabled: true,
        kind: DockKind::Name,
        ..Default::default()
    });
    let running = app.tool.as_ref().map(|tool| tool.cmd.to_owned());
    let names: Vec<(String, String)> = hand
        .tools
        .iter()
        .map(|item| match plain_name(&item.id) {
            Some(name) if name != item.label => (name.to_owned(), item.label.clone()),
            _ => (item.label.clone(), item.shortcut.clone()),
        })
        .collect();
    let middle: Vec<DockButton<'_>> = hand
        .choices
        .iter()
        .map(|choice| DockButton {
            key: choice.key,
            icon: choice.icon,
            label: choice.label,
            enabled: true,
            selected: choice.selected,
            ..Default::default()
        })
        .chain(hand.tools.iter().zip(&names).map(|(item, (label, hint))| DockButton {
            key: &item.id,
            icon: &item.icon,
            label,
            hint,
            enabled: item.enabled,
            selected: running.as_deref() == Some(item.id.as_str()),
            ..Default::default()
        }))
        .collect();
    let answers: Vec<_> = hand
        .answers
        .iter()
        .map(|(answer, label, enabled)| DockButton {
            key: answer.key(),
            icon: answer.icon(),
            label,
            enabled: *enabled,
            kind: if answer.primary() { DockKind::Primary } else { DockKind::Plain },
            ..Default::default()
        })
        .collect();
    let gap = t.space_2;
    let wide = |buttons: &[DockButton<'_>]| buttons.iter().map(|b| b.width(ctx) + gap).sum::<f32>();
    let more_width = 30.0;
    // A way to every tool, where the bar holds tools.
    let search = DockButton { key: "search", icon: "zoom", label: tr!("witness.all_tools"), hint: "S", enabled: true, ..Default::default() };
    let with_search = !hand.tools.is_empty();
    let mut shown = middle.len();
    let room = (free.width() - 2.0 * t.space_12).max(0.0);
    let width_of = |shown: usize| {
        let mut groups = 0;
        let mut width = 2.0 * HAND_PADDING;
        let mut group = |w: f32| {
            if w > 0.0 {
                width += w + if groups > 0 { RULE } else { 0.0 };
                groups += 1;
            }
        };
        group(chip.as_ref().map_or(0.0, |c| c.width(ctx)));
        let more = if hand.more || shown < middle.len() { more_width } else { 0.0 };
        group(wide(middle.get(..shown).unwrap_or_default()) + more);
        group(if with_search { search.width(ctx) } else { 0.0 });
        group(if answers.is_empty() { 0.0 } else { wide(&answers) + t.space_4 * (answers.len() - 1) as f32 });
        width
    };
    while shown > hand.choices.len() && width_of(shown) > room {
        shown -= 1;
    }
    let height = dock::TOOL_HEIGHT + 2.0 * HAND_PADDING;
    let size = vec2(width_of(shown), height);
    let wanted = solidcraft_engine::panels::Point { x: free.center().x, y: free.bottom() - height / 2.0 - t.space_12 };
    let Some(rect) = region
        .place_footprint(solidcraft_engine::panels::Size { width: size.x, height: size.y }, wanted, t.space_4)
        .map(crate::panel_runtime::egui_rect)
    else {
        return;
    };
    crate::scenario::publish_rect("witness:hand", rect);
    let container = Container::new(ctx, Surface::Panel);
    let frame = container.frame(ctx, t.overlay, crate::frame::Side::Right);
    let mut asked = None;
    container.area(egui::Id::unique("sc_witness_hand")).order(egui::Order::Middle).fixed_pos(rect.min).fade_in(false).show(ctx, |ui| {
        let (outer, _) = ui.allocate_exact_size(rect.size(), Sense::click());
        Container::paint_frame(ui.painter(), frame, outer);
        let inner = outer.shrink(HAND_PADDING);
        let mut x = inner.left();
        let rule = |ui: &egui::Ui, x: &mut f32| {
            if *x > inner.left() {
                ui.painter().vline(*x + RULE / 2.0 - gap / 2.0, inner.y_range().shrink(10.0), t.secondary_border(t.border));
                *x += RULE;
            }
        };
        let place = |x: &mut f32, width: f32, height: f32, gap: f32| {
            let at = Rect::from_center_size(pos2(*x + width / 2.0, inner.center().y), vec2(width, height));
            *x += width + gap;
            at
        };
        if let Some(chip) = &chip {
            let clears = hand.chip.as_ref().is_some_and(|chip| chip.clears);
            let at = place(&mut x, chip.width(ctx), dock::TOOL_HEIGHT, 0.0);
            crate::scenario::publish_target("witness:hand:chip", at);
            let response = chip.show(ui, at);
            if clears && response.backing_on_hover_text(tr!("witness.clear_selection")).clicked() {
                asked = Some(Asked::Clear);
            }
        }
        if shown > 0 {
            rule(ui, &mut x);
        }
        for (index, button) in middle.iter().take(shown).enumerate() {
            let at = place(&mut x, button.width(ctx), dock::TOOL_HEIGHT, gap);
            crate::scenario::publish_target(&format!("witness:hand:{}", button.key), at);
            let response = button.show(ui, at);
            if let Some(choice) = hand.choices.get(index) {
                if response.clicked() {
                    asked = Some(Asked::Choose(choice.key));
                }
            } else if let Some(item) = hand.tools.get(index - hand.choices.len()) {
                let mut tip = item.label.clone();
                if !item.shortcut.is_empty() {
                    tip = format!("{tip} ({})", item.shortcut);
                }
                if let Some(why) = item.tip.as_ref().filter(|_| !item.enabled) {
                    tip = format!("{tip}\n{why}");
                }
                if response.backing_on_hover_text(tip).clicked() && item.enabled {
                    asked = Some(Asked::Start(item.clone(), at));
                }
            }
        }
        if hand.more || shown < middle.len() {
            let at = place(&mut x, more_width - gap, dock::TOOL_HEIGHT, gap);
            crate::scenario::publish_target("witness:hand:more", at);
            let response = ui.interact(at, ui.scope_id().with("witness_more"), Sense::click());
            if response.hovered() {
                ui.painter().rect_filled(at, t.radius_md, t.hover);
            }
            crate::icons::paint_icon(ui.painter(), Rect::from_center_size(at.center(), vec2(18.0, 18.0)), "dots", 1.0);
            response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, tr!("witness.more_tools")));
            if response.backing_on_hover_text(tr!("witness.more_tools")).clicked() {
                asked = Some(Asked::More(at));
            }
        }
        if with_search {
            rule(ui, &mut x);
            let at = place(&mut x, search.width(ctx), dock::TOOL_HEIGHT, 0.0);
            crate::scenario::publish_target("witness:hand:search", at);
            if search.show(ui, at).backing_on_hover_text(tr!("witness.search_tip")).clicked() {
                asked = Some(Asked::Search(at));
            }
        }
        if !answers.is_empty() {
            rule(ui, &mut x);
        }
        for (button, (answer, _, enabled)) in answers.iter().zip(&hand.answers) {
            let at = place(&mut x, button.width(ctx), dock::ANSWER_HEIGHT, gap + t.space_4);
            crate::scenario::publish_target(&format!("witness:hand:{}", answer.key()), at);
            if button.show(ui, at).clicked() && *enabled {
                asked = Some(Asked::Answer(*answer));
            }
        }
    });
    let mut covered = rect;
    if !hand.hint.is_empty() {
        covered = covered.union(show_hint(ctx, rect, free, &hand.hint));
    }
    app.shell.witness.hand = Some(covered);
    if let Some(asked) = asked {
        run(app, asked);
    }
}

/// The line of help, centred above the bar.
fn show_hint(ctx: &egui::Context, bar: Rect, free: Rect, text: &str) -> Rect {
    let t = Tokens::get();
    let font = egui::FontId::proportional(t.font_small);
    let most = (free.width() - 4.0 * t.space_12).max(80.0);
    let galley = ctx.fonts_mut(|fonts| {
        let mut job = egui::text::LayoutJob::simple_singleline(text.to_owned(), font, t.text);
        job.wrap = egui::text::TextWrapping::truncate_at_width(most);
        fonts.layout_job(job)
    });
    let size = galley.size() + vec2(t.space_12 * 2.0, t.space_6 * 2.0);
    let rect = Rect::from_center_size(pos2(bar.center().x, bar.top() - HINT_GAP - size.y / 2.0), size);
    let container = Container::new(ctx, Surface::Navigation);
    let frame = container.frame(ctx, t.overlay, crate::frame::Side::Right);
    container.area(egui::Id::unique("sc_witness_hint")).order(egui::Order::Middle).interactable(false).fixed_pos(rect.min).fade_in(false).show(
        ctx,
        |ui| {
            let (outer, _) = ui.allocate_exact_size(rect.size(), Sense::hover());
            Container::paint_frame(ui.painter(), frame.corner_radius((size.y / 2.0) as u8), outer);
            ui.painter().galley(outer.center() - galley.size() / 2.0, galley, t.text);
        },
    );
    crate::scenario::publish_rect("witness:hint", rect);
    rect
}

fn run(app: &mut SolveApp, asked: Asked) {
    match asked {
        Asked::Clear => drop(app.run("select.clear", json!({}))),
        Asked::Choose(key) => {
            if let Some(dialog) = &mut app.dialog {
                choose(dialog, key);
            } else if key == SIMPLE {
                app.shell.witness.finish.more = false;
            } else if crate::render_workspace::active(app) {
                crate::render_workspace::select_stage(app, key);
            }
        }
        Asked::Start(item, at) if item.id == "drawing.create" => {
            // The Drawing workspace asks for the sheet.
            if let Err(reason) = crate::workspace::enter(app, "drawing") {
                app.set_status(reason, true);
            }
            let _ = at;
        }
        Asked::Start(item, at) => crate::context_menu::run_item(app, &item, at.center_top()),
        Asked::More(at) if app.session.has_selection() => crate::quick_menu::open(app, at.center_top()),
        Asked::More(at) | Asked::Search(at) => crate::shortcut_box::open(app, Some(at.center_top())),
        Asked::Answer(answer) => match answer {
            Answer::Dialog(action) => app.viewport.corner = Some(action),
            Answer::FinishTool => crate::toolbar::finish_tool(app),
            Answer::FinishSketch => app.start_pinned("sketch.finish", None),
            Answer::CancelSketch => app.start_pinned("sketch.cancel", None),
            Answer::PullUp => {
                app.shell.witness.pull = true;
                app.start_pinned("sketch.finish", None);
            }
            Answer::Render => app.start("render.start"),
            Answer::StopRender => app.start("render.cancel"),
            Answer::SavePicture => app.start("render.export"),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scenario::Harness;

    fn witness() -> Harness {
        let mut h = Harness::new();
        h.app.run("view.layout", json!({"mode": "witness"})).unwrap();
        h.frames(4);
        h
    }

    fn ids(app: &SolveApp) -> Vec<String> {
        hand_of(app).map(|hand| hand.tools.into_iter().map(|item| item.id).collect()).unwrap_or_default()
    }

    /// Every tool the bar names is a command, and every stage has tools.
    #[test]
    fn every_listed_tool_is_a_command() {
        for id in START.iter().chain(SHAPE).chain(DRAW).chain(ASSEMBLE).chain(MAKE).chain(FIRST) {
            let spec = solidcraft_engine::find_command(id);
            assert!(spec.is_some_and(|spec| spec.planned.is_none()), "{id}");
        }
        for (id, _) in [("sketch.create", 0), ("solid.fillet", 0), ("solid.extrude", 0)] {
            assert!(plain_name(id).is_some(), "{id}");
        }
    }

    /// The bar follows the work: an empty design, an open sketch, a selection, a dialog.
    #[test]
    fn the_bar_follows_the_work() {
        let mut h = witness();
        assert!(h.app.shell.witness.hand.is_some(), "the bar is drawn");
        assert_eq!(ids(&h.app).first().map(String::as_str), Some("sketch.create"));
        h.app.run("sketch.create", json!({"plane": "XY"})).unwrap();
        h.frame();
        assert_eq!(stage(&h.app), Stage::Draw);
        assert!(ids(&h.app).contains(&"sketch.line".to_owned()));
        let answers: Vec<_> = hand_of(&h.app).unwrap().answers.into_iter().map(|(answer, _, _)| answer).collect();
        assert_eq!(answers, [Answer::CancelSketch, Answer::FinishSketch, Answer::PullUp]);
        h.app.run("sketch.cancel", json!({})).unwrap();
        h.app.run("solid.box", json!({"length": 20, "width": 20, "height": 10, "body_name": "Plate"})).unwrap();
        h.frame();
        h.app.session.selection = vec![Sel::Body { name: "Plate".into() }];
        let hand = hand_of(&h.app).unwrap();
        assert!(hand.chip.as_ref().is_some_and(|chip| chip.clears) && !hand.tools.is_empty());
        h.app.session.selection.clear();
        h.app.start("solid.cylinder");
        h.frame();
        if h.app.dialog.is_some() {
            let hand = hand_of(&h.app).unwrap();
            assert!(hand.tools.is_empty() && hand.answers.iter().any(|(answer, _, _)| *answer == Answer::Dialog(Action::Cancel)));
        }
    }

    /// A tool's window has the plain name first and the CAD name behind it.
    #[test]
    fn a_window_has_its_plain_name_first() {
        assert_eq!(window_name("EXTRUDE").as_deref(), Some("Pull up (Extrude)"));
        assert_eq!(window_name("Fillet").as_deref(), Some("Round edges (Fillet)"));
        assert_eq!(window_name("no such window"), None);
    }

    /// The bar's choices are the dialog's own: a fillet becomes a chamfer, an extrusion a cut.
    #[test]
    fn the_choices_change_the_open_dialog() {
        let mut h = witness();
        h.app.run("solid.box", json!({"length": 20, "width": 20, "height": 10})).unwrap();
        h.app.start("solid.fillet");
        h.frame();
        let dialog = h.app.dialog.as_mut().expect("the fillet's window");
        assert_eq!(choices(dialog).iter().map(|choice| choice.selected).collect::<Vec<_>>(), [true, false]);
        choose(dialog, "flat");
        assert!(matches!(dialog.kind, Kind::Fillet { chamfer: true, .. }));
        h.app.dialog = None;
        h.app.start("solid.cylinder");
        h.frame();
        let dialog = h.app.dialog.as_mut().expect("the cylinder's window");
        choose(dialog, "cut");
        assert_eq!(choices(dialog).iter().find(|choice| choice.selected).map(|choice| choice.key), Some("cut"));
    }
}
