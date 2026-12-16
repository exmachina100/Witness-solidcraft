//! The Witness layout (`view.layout` `witness`): each question has one place. The row along the
//! top says where you are (Draw, Shape, Assemble, Finish, Make), the panels at the left say what
//! the design is made of, the bar at the bottom of the view has the tools that take the selection,
//! and the column at the right looks at the model. Every command stays where it was in the ribbon
//! too: All tools opens the whole ribbon over the view.
//!
//! The layout adds no command and no state to a design: each button starts what the ribbon, a menu
//! or a dialog's own button starts.

use crate::ui_kit::BackingTooltipExt as _;
use crate::ui_kit::dock::{self, DockButton, DockKind};
use crate::ui_kit::{Action, Container, Item, LayoutMode, Surface};
use egui::{Rect, Sense, pos2, vec2};
use serde_json::json;
use solidcraft_engine::Sel;
use solidcraft_theme::Tokens;

use crate::SolveApp;

/// What the layout keeps between frames.
#[derive(Default)]
pub(crate) struct State {
    /// The stage chosen in the row, for the two that are no mode of the application.
    chosen: Option<Stage>,
    /// The bar of tools as it was last drawn: the view keeps its controls clear of it.
    pub hand: Option<Rect>,
    /// The history waits to be docked under the Browser, or back at the bottom.
    dock: Option<&'static str>,
    /// The view layout menu is open.
    views_open: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Stage {
    Draw,
    Shape,
    Assemble,
    Finish,
    Make,
}

impl Stage {
    const ALL: [Self; 5] = [Self::Draw, Self::Shape, Self::Assemble, Self::Finish, Self::Make];

    fn key(self) -> &'static str {
        match self {
            Self::Draw => "draw",
            Self::Shape => "shape",
            Self::Assemble => "assemble",
            Self::Finish => "finish",
            Self::Make => "make",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Draw => tr!("witness.stage.draw"),
            Self::Shape => tr!("witness.stage.shape"),
            Self::Assemble => tr!("witness.stage.assemble"),
            Self::Finish => tr!("witness.stage.finish"),
            Self::Make => tr!("witness.stage.make"),
        }
    }

    fn tip(self) -> &'static str {
        match self {
            Self::Draw => tr!("witness.stage.draw_tip"),
            Self::Shape => tr!("witness.stage.shape_tip"),
            Self::Assemble => tr!("witness.stage.assemble_tip"),
            Self::Finish => tr!("witness.stage.finish_tip"),
            Self::Make => tr!("witness.stage.make_tip"),
        }
    }

    fn icon(self) -> &'static str {
        match self {
            Self::Draw => "sketch",
            Self::Shape => "box",
            Self::Assemble => "joint",
            Self::Finish => "appearance",
            Self::Make => "mesh_export",
        }
    }
}

/// Whether the layout draws this window. An embedded view and a pop-out window keep their own.
pub(crate) fn on(app: &SolveApp) -> bool {
    app.ui.layout == LayoutMode::Witness && !app.embedded && !app.view_windows.is_child()
}

/// Whether the model is in front: Render, Drawing and a plugin's workspace keep the ribbon, with
/// all of their tools, below the row of stages.
pub(crate) fn plain(app: &SolveApp) -> bool {
    on(app)
        && !crate::render_workspace::active(app)
        && !crate::drawing_workspace::active(app)
        && !crate::workspace::sheet_scope(app)
        && crate::plugin_workspaces::active_id(app).is_none()
}

/// Where the user is.
pub(crate) fn stage(app: &SolveApp) -> Stage {
    if crate::render_workspace::active(app) {
        Stage::Finish
    } else if crate::drawing_workspace::active(app) {
        Stage::Make
    } else if app.session.active_sketch.is_some() || app.dialog.as_ref().is_some_and(|d| matches!(d.kind, crate::dialogs::Kind::Sketch)) {
        Stage::Draw
    } else if app.session.assembling() {
        Stage::Assemble
    } else {
        app.shell.witness.chosen.unwrap_or(Stage::Shape)
    }
}

/// Go to `stage`. An open sketch is finished on the way, as Finish Sketch does.
pub(crate) fn go(app: &mut SolveApp, stage: Stage) {
    let workspace = if stage == Stage::Finish { "render" } else { "design" };
    if stage != Stage::Draw && app.session.active_sketch.is_some() {
        crate::toolbar::finish_tool(app);
        app.start_pinned("sketch.finish", None);
        if app.session.active_sketch.is_some() {
            // The refusal is in the status line.
            return;
        }
    }
    if let Err(reason) = crate::workspace::enter(app, workspace) {
        app.set_status(reason, true);
        return;
    }
    app.shell.witness.chosen = matches!(stage, Stage::Assemble | Stage::Make).then_some(stage);
    let tab = match stage {
        Stage::Draw => {
            if app.session.active_sketch.is_none() {
                app.start("sketch.create");
            }
            return;
        }
        Stage::Shape => "MODEL",
        Stage::Assemble => "ASSEMBLE",
        Stage::Make => "INSERT",
        Stage::Finish => return,
    };
    if crate::workspace::visible_tabs(app).contains(&tab) {
        app.ui.tab = tab.into();
    }
}

// ---------------------------------------------------------------------------------------------
// The row along the top
// ---------------------------------------------------------------------------------------------

const ROW_PADDING: f32 = 4.0;
const ROW_HEIGHT: f32 = dock::STAGE_HEIGHT + 2.0 * ROW_PADDING;
const STAGE_WIDTH: f32 = 108.0;
const STAGE_MIN_WIDTH: f32 = 60.0;
const SIDE_WIDTH: f32 = 104.0;
const VIEW_BUTTON: f32 = 30.0;
const SEARCH_WIDTH: f32 = 168.0;

/// The layouts with a button of their own; the menu beside them has every one.
const LAYOUTS: [&str; 3] = ["layout.single", "layout.side_by_side", "layout.grid"];

/// The row's three cards: the buttons at the left, the stages, the views.
pub(crate) struct Row {
    pub tools: Rect,
    pub stages: Rect,
    pub views: Rect,
    /// Search commands, where the window has room for it beside the views.
    pub search: Option<Rect>,
    pub bottom: f32,
}

impl Row {
    pub fn cards(&self) -> [Rect; 3] {
        [self.tools, self.stages, self.views]
    }

    /// The cards and the search box: what the view keeps clear of.
    pub fn covered(&self) -> Vec<Rect> {
        self.cards().into_iter().chain(self.search).collect()
    }
}

pub(crate) fn row(available: Rect) -> Row {
    let gap = crate::ui_kit::SHELL_GAP;
    let top = available.top() + gap;
    let (left, right) = (available.left() + gap, (available.right() - gap).max(available.left() + gap));
    let views_width = VIEW_BUTTON * 4.0 + 2.0 * ROW_PADDING;
    let room = (right - left - views_width - 2.0 * gap).max(0.0);
    // Two buttons at the left and five stages share what the views leave.
    let wanted = SIDE_WIDTH * 2.0 + STAGE_WIDTH * 5.0 + 4.0 * ROW_PADDING;
    let scale =
        if wanted > room { ((room - 4.0 * ROW_PADDING) / (wanted - 4.0 * ROW_PADDING)).clamp(STAGE_MIN_WIDTH / STAGE_WIDTH, 1.0) } else { 1.0 };
    let side = SIDE_WIDTH * 2.0 * scale + 2.0 * ROW_PADDING;
    let stages = STAGE_WIDTH * 5.0 * scale + 2.0 * ROW_PADDING;
    let tools = Rect::from_min_size(pos2(left, top), vec2(side, ROW_HEIGHT));
    let views = Rect::from_min_size(pos2(right - views_width, top), vec2(views_width, ROW_HEIGHT));
    // In the middle of the window, or as near to it as the cards at its sides let it.
    let x = (available.center().x - stages / 2.0).min(views.left() - gap - stages).max(tools.right() + gap);
    let stages = Rect::from_min_size(pos2(x, top), vec2(stages, ROW_HEIGHT));
    let free = views.left() - stages.right() - 2.0 * gap;
    let search = (free >= SEARCH_WIDTH).then(|| {
        let center = pos2(views.left() - gap - SEARCH_WIDTH / 2.0, views.center().y);
        Rect::from_center_size(center, vec2(SEARCH_WIDTH, dock::STAGE_HEIGHT))
    });
    Row { tools, stages, views, search, bottom: top + ROW_HEIGHT + gap }
}

/// What is left of `available` below the row.
pub(crate) fn below_row(available: Rect) -> Rect {
    let mut rest = available;
    rest.min.y = row(available).bottom.min(available.bottom());
    rest
}

/// Draw the row.
pub(crate) fn show_row(app: &mut SolveApp, ui: &mut egui::Ui, available: Rect) {
    let t = Tokens::get();
    let row = row(available);
    let slot = egui::Id::unique("sc_ribbon_search");
    if plain(app) {
        // The ribbon gives the box its place while it is open, and takes it away again here.
        ui.ctx().data_mut(|data| match row.search {
            Some(rect) => {
                data.insert_temp(slot, rect);
            }
            None => data.remove::<Rect>(slot),
        });
        if app.ui.ribbon_open {
            // The whole ribbon covers the row.
            return;
        }
    }
    let host = Container::for_layout(app.ui.layout, Surface::Chrome);
    let frame = host.frame(ui.ctx(), t.toolbar, crate::frame::Side::Left);
    for card in row.cards() {
        ui.interact(card, ui.scope_id().with(("witness_card", card.left() as i32)), Sense::click());
        Container::paint_frame(ui.painter(), frame, card);
    }
    // The buttons at the left.
    let inner = row.tools.shrink(ROW_PADDING);
    let width = inner.width() / 2.0;
    let cell = |index: f32, inner: Rect, width: f32| {
        Rect::from_min_size(pos2(inner.left() + width * index, inner.top()), vec2(width, inner.height())).shrink2(vec2(1.0, 0.0))
    };
    let open = app.ui.ribbon_open;
    let all = DockButton { key: "all_tools", icon: "grid", label: tr!("witness.all_tools"), enabled: true, selected: open, ..Default::default() };
    let at = cell(0.0, inner, width);
    crate::scenario::publish_target("witness:all_tools", at);
    if all.show_stage(ui, at).backing_on_hover_text(tr!("witness.all_tools_tip")).clicked() {
        if plain(app) {
            app.ui.ribbon_open = !open;
        } else {
            // The ribbon of this workspace is on the screen: search has the rest.
            crate::shortcut_box::open(app, Some(at.left_bottom()));
        }
    }
    let sizes_open = crate::params_dialog::is_open(app);
    let sizes = DockButton { key: "sizes", icon: "params", label: tr!("witness.sizes"), enabled: true, selected: sizes_open, ..Default::default() };
    let at = cell(1.0, inner, width);
    crate::scenario::publish_target("witness:sizes", at);
    if sizes.show_stage(ui, at).backing_on_hover_text(tr!("witness.sizes_tip")).clicked() {
        if sizes_open {
            crate::params_dialog::close(app);
        } else {
            app.start("parameters.change");
        }
    }
    // The stages.
    let inner = row.stages.shrink(ROW_PADDING);
    let width = inner.width() / 5.0;
    let current = stage(app);
    let mut chosen = None;
    for (index, stage) in Stage::ALL.into_iter().enumerate() {
        let at = cell(index as f32, inner, width);
        crate::scenario::publish_target(&format!("witness:stage:{}", stage.key()), at);
        let button = DockButton {
            key: stage.key(),
            icon: stage.icon(),
            label: stage.label(),
            enabled: true,
            selected: stage == current,
            ..Default::default()
        };
        if button.show_stage(ui, at).backing_on_hover_text(stage.tip()).clicked() {
            chosen = Some(stage);
        }
    }
    if let Some(stage) = chosen {
        go(app, stage);
    }
    show_views(app, ui, row.views.shrink(ROW_PADDING));
}

/// One, two or four views with one click, and the menu with every layout, the links between the
/// cameras, the windows and the standard views.
fn show_views(app: &mut SolveApp, ui: &mut egui::Ui, inner: Rect) {
    let current = crate::documents::current_layout(app);
    let mut action = None;
    let mut quad = false;
    for (index, layout) in LAYOUTS.into_iter().enumerate() {
        let at = Rect::from_min_size(pos2(inner.left() + VIEW_BUTTON * index as f32, inner.top()), vec2(VIEW_BUTTON, inner.height()));
        crate::scenario::publish_target(&format!("witness:{layout}"), at);
        let tip = match index {
            0 => tr!("witness.views.one"),
            1 => tr!("witness.views.two"),
            _ => tr!("witness.views.four"),
        };
        let response = dock::layout_button(ui, at.shrink2(vec2(1.0, 0.0)), layout, current == layout);
        response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, current == layout, tip));
        if response.backing_on_hover_text(tip).clicked() {
            action = Some(layout.to_owned());
            quad = layout == "layout.grid" && current == "layout.single";
        }
    }
    let at = Rect::from_min_size(pos2(inner.left() + VIEW_BUTTON * 3.0, inner.top()), vec2(VIEW_BUTTON, inner.height()));
    crate::scenario::publish_target("witness:views", at);
    let was_open = app.shell.witness.views_open;
    let more = DockButton { key: "views", icon: "dots", enabled: true, selected: was_open, kind: DockKind::Plain, ..Default::default() };
    let response = ui.interact(at, ui.scope_id().with("witness_views"), Sense::click());
    if was_open || response.hovered() {
        ui.painter().rect_filled(at, Tokens::get().radius_md, if was_open { Tokens::get().selected_bg } else { Tokens::get().hover });
    }
    crate::icons::paint_icon(ui.painter(), Rect::from_center_size(at.center(), vec2(18.0, 18.0)), more.icon, 1.0);
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, was_open, tr!("witness.views.menu")));
    if response.backing_on_hover_text(tr!("witness.views.menu")).clicked() {
        app.shell.witness.views_open = !was_open;
    }
    if app.shell.witness.views_open {
        let items = view_items(app, current);
        let output =
            crate::ui_kit::Menu::popup(ui.ctx(), egui::Id::unique("sc_witness_views"), crate::ui_kit::MenuAnchor::Rect(at), &items, !was_open);
        if output.close {
            app.shell.witness.views_open = false;
        }
        if let Some(item) = output.picked {
            action = Some(item.id);
        }
    }
    if let Some(id) = action {
        if solidcraft_engine::find_command(&id).is_some() {
            app.start(&id);
        } else {
            // Four views are the model from the front, the right and the top beside the one you had.
            let fill = app.docs.layout_fill;
            if quad && fill == crate::documents::LayoutFill::default() {
                app.docs.layout_fill = crate::documents::LayoutFill::Standard;
            }
            crate::design_view_ui::handle(app, ui.ctx(), crate::app_bar::TabAction::LayoutMenu { id });
            if quad {
                app.docs.layout_fill = fill;
            }
        }
    }
}

/// The rows of the views' menu: the standard views with their keys, then every row of the view
/// layout menu in the tab strip.
fn view_items(app: &SolveApp, current: &str) -> Vec<Item> {
    let views = [
        ("view.front", "Front View"),
        ("view.back", "Back View"),
        ("view.right", "Right View"),
        ("view.left", "Left View"),
        ("view.top", "Top View"),
        ("view.bottom", "Bottom View"),
        ("view.isometric", "Isometric View"),
        ("view.home", "Home View"),
        ("view.fit", "Fit"),
        ("view.perspective", "Perspective view"),
    ];
    let angles = views.into_iter().map(|(id, label)| crate::context_menu::cmd(app, id, label)).collect();
    let mut items = vec![Item::submenu("witness.angles", tr!("witness.views.angles"), "perspective", angles), Item::sep()];
    let rows = crate::design_view_ui::layout_menu();
    items.extend(crate::ui_kit::view_layout_menu::rows(&rows, current, app.docs.layout_fill.key(), &crate::design_view_ui::window_layout(app)));
    items
}

// ---------------------------------------------------------------------------------------------
// The bar at the bottom of the view
// ---------------------------------------------------------------------------------------------

/// The most tools the bar shows; the rest are one click away in its menu.
const MOST_TOOLS: usize = 8;
const HAND_PADDING: f32 = 5.0;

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
struct Hand {
    /// What is in the hand: the selection, or the tool that runs.
    chip: Option<String>,
    /// A click on the chip puts the selection down.
    clears: bool,
    tools: Vec<Item>,
    /// More tools take the selection than the bar shows.
    more: bool,
    answers: Vec<(Answer, String, bool)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Answer {
    /// The open dialog's own buttons.
    Dialog(Action),
    /// Put the sketch tool down, with what it drew.
    FinishTool,
    FinishSketch,
    CancelSketch,
}

impl Answer {
    fn key(self) -> &'static str {
        match self {
            Self::Dialog(Action::Ok) | Self::FinishTool | Self::FinishSketch => "done",
            _ => "cancel",
        }
    }
    fn primary(self) -> bool {
        self.key() == "done"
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
        _ if app.session.doc.features.is_empty() => START,
        _ => SHAPE,
    }
}

fn hand_of(app: &SolveApp) -> Option<Hand> {
    let none = || Hand { chip: None, clears: false, tools: Vec::new(), more: false, answers: Vec::new() };
    if let Some(dialog) = &app.dialog {
        if !crate::dialogs::corner_confirms(dialog) {
            return None;
        }
        let (ok, cancel) = crate::dialogs::action_labels(&dialog.kind);
        let placing = matches!(dialog.kind, crate::dialogs::Kind::Sketch);
        let chip = if placing {
            tr!("witness.pick_plane").to_owned()
        } else {
            {
                let title = solidcraft_ui_text::tr_label(crate::dialogs::title_of(dialog));
                if title.chars().any(char::is_lowercase) { title.to_owned() } else { crate::workspace::word_cased(title) }
            }
        };
        let mut answers = vec![(Answer::Dialog(Action::Cancel), solidcraft_ui_text::tr_label(cancel).to_owned(), true)];
        if !ok.is_empty() && !placing {
            let label = if ok == "OK" { tr!("witness.done") } else { solidcraft_ui_text::tr_label(ok) };
            answers.push((Answer::Dialog(Action::Ok), label.to_owned(), app.viewport.corner_ok));
        }
        return Some(Hand { chip: Some(chip), answers, ..none() });
    }
    let sketching = app.session.active_sketch.is_some();
    if let Some(tool) = &app.tool {
        let name =
            solidcraft_engine::find_command(tool.cmd).map_or_else(String::new, |spec| solidcraft_ui_text::tr_command(spec.id, spec.label).to_owned());
        let tools = if sketching { items_of(app, DRAW) } else { Vec::new() };
        return Some(Hand { chip: Some(name), tools, answers: vec![(Answer::FinishTool, tr!("witness.done").to_owned(), true)], ..none() });
    }
    let answers = if sketching {
        let enabled = |id: &str| solidcraft_engine::find_command(id).is_some_and(|spec| spec.info(&app.session).enabled);
        vec![
            (Answer::CancelSketch, solidcraft_ui_text::tr_label("Cancel").to_owned(), enabled("sketch.cancel")),
            (Answer::FinishSketch, tr!("witness.finish_drawing").to_owned(), enabled("sketch.finish")),
        ]
    } else {
        Vec::new()
    };
    if let Some(chip) = selection_words(&app.session.selection) {
        let mut tools = crate::quick_menu::fitting(app);
        tools.sort_by_key(|item| FIRST.iter().position(|id| *id == item.id).unwrap_or(FIRST.len()));
        if tools.is_empty() {
            // Nothing takes just this: the tools of the stage stay, and ask for what they need.
            tools = items_of(app, stage_tools(app));
        }
        let more = tools.len() > MOST_TOOLS;
        tools.truncate(MOST_TOOLS);
        return Some(Hand { chip: Some(chip), clears: true, tools, more, answers });
    }
    Some(Hand { tools: items_of(app, stage_tools(app)), answers, ..none() })
}

/// Draw the bar, and start or answer what is clicked. Before `dialogs::show`: an answer is for the
/// dialog of this frame, as the view's corner pair is.
pub(crate) fn show_hand(app: &mut SolveApp, ctx: &egui::Context) {
    app.shell.witness.hand = None;
    if !plain(app) || app.home.open {
        return;
    }
    let (Some(hand), Some(content)) = (hand_of(app), app.shell.content) else { return };
    let t = Tokens::get();
    // The free space without the bar itself: it was set aside above.
    let Ok(region) = crate::viewport::control_region(app, content) else { return };
    let free = crate::shell::workspace_content(app, content);
    let chip = hand.chip.as_deref().map(|label| DockButton {
        key: "chip",
        icon: if hand.clears { "close" } else { "" },
        label,
        enabled: hand.clears,
        kind: if hand.clears { DockKind::Plain } else { DockKind::Name },
        ..Default::default()
    });
    let answers: Vec<_> = hand
        .answers
        .iter()
        .map(|(answer, label, enabled)| DockButton {
            key: answer.key(),
            icon: if answer.primary() { "finish" } else { "" },
            label,
            enabled: *enabled,
            kind: if answer.primary() { DockKind::Primary } else { DockKind::Plain },
            ..Default::default()
        })
        .collect();
    let names: Vec<(String, String)> = hand
        .tools
        .iter()
        .map(|item| match plain_name(&item.id) {
            Some(name) if name != item.label => (name.to_owned(), item.label.clone()),
            _ => (item.label.clone(), item.shortcut.clone()),
        })
        .collect();
    let running = app.tool.as_ref().map(|tool| tool.cmd.to_owned());
    let tools: Vec<_> = hand
        .tools
        .iter()
        .zip(&names)
        .map(|(item, (label, hint))| DockButton {
            key: &item.id,
            icon: &item.icon,
            label,
            hint,
            enabled: item.enabled,
            selected: running.as_deref() == Some(item.id.as_str()),
            kind: DockKind::Tool,
        })
        .collect();
    let gap = t.space_4;
    let wide = |buttons: &[DockButton<'_>]| buttons.iter().map(|b| b.width(ctx) + gap).sum::<f32>();
    let more_width = 34.0 + gap;
    let mut shown = tools.len();
    let room = (free.width() - 2.0 * t.space_12).max(0.0);
    let width_of = |shown: usize| {
        let more = if hand.more || shown < tools.len() { more_width } else { 0.0 };
        chip.as_ref().map_or(0.0, |c| c.width(ctx) + gap) + wide(tools.get(..shown).unwrap_or_default()) + more + wide(&answers) - gap
            + 2.0 * HAND_PADDING
    };
    while shown > 0 && width_of(shown) > room {
        shown -= 1;
    }
    let height = if tools.is_empty() { dock::STAGE_HEIGHT } else { dock::TOOL_HEIGHT } + 2.0 * HAND_PADDING;
    let size = vec2(width_of(shown), height);
    let wanted = solidcraft_engine::panels::Point { x: free.center().x, y: free.bottom() - height / 2.0 - t.space_12 };
    let Some(rect) = region
        .place_footprint(solidcraft_engine::panels::Size { width: size.x, height: size.y }, wanted, t.space_4)
        .map(crate::panel_runtime::egui_rect)
    else {
        return;
    };
    app.shell.witness.hand = Some(rect);
    crate::scenario::publish_rect("witness:hand", rect);
    let container = Container::new(ctx, Surface::Panel);
    let frame = container.frame(ctx, t.overlay, crate::frame::Side::Right);
    let (mut started, mut answered, mut cleared, mut more) = (None, None, false, None);
    container.area(egui::Id::unique("sc_witness_hand")).order(egui::Order::Middle).fixed_pos(rect.min).fade_in(false).show(ctx, |ui| {
        let (outer, _) = ui.allocate_exact_size(rect.size(), Sense::click());
        Container::paint_frame(ui.painter(), frame, outer);
        let inner = outer.shrink(HAND_PADDING);
        let mut x = inner.left();
        let mut next = |width: f32, height: f32| {
            let at = Rect::from_center_size(pos2(x + width / 2.0, inner.center().y), vec2(width, height));
            x += width + gap;
            at
        };
        if let Some(chip) = &chip {
            let at = next(chip.width(ctx), dock::STAGE_HEIGHT);
            crate::scenario::publish_target("witness:hand:chip", at);
            // A name, not a button, unless it puts the selection down.
            let shown = DockButton { enabled: true, ..*chip };
            let response = ui.add_enabled_ui(hand.clears, |ui| {
                ui.set_opacity(1.0);
                shown.show(ui, at)
            });
            if hand.clears && response.inner.backing_on_hover_text(tr!("witness.clear_selection")).clicked() {
                cleared = true;
            }
        }
        for ((button, item), (_, hint)) in tools.iter().zip(&hand.tools).zip(&names).take(shown) {
            let at = next(button.width(ctx), dock::TOOL_HEIGHT);
            crate::scenario::publish_target(&format!("witness:hand:{}", item.id), at);
            let mut tip = item.label.clone();
            if !item.shortcut.is_empty() && *hint != item.shortcut {
                tip = format!("{tip} ({})", item.shortcut);
            }
            if let Some(why) = item.tip.as_ref().filter(|_| !item.enabled) {
                tip = format!("{tip}\n{why}");
            }
            if button.show(ui, at).backing_on_hover_text(tip).clicked() && item.enabled {
                started = Some((item.clone(), at));
            }
        }
        if hand.more || shown < tools.len() {
            let at = next(more_width - gap, dock::TOOL_HEIGHT);
            crate::scenario::publish_target("witness:hand:more", at);
            let response = ui.interact(at, ui.scope_id().with("witness_more"), Sense::click());
            if response.hovered() {
                ui.painter().rect_filled(at, t.radius_md, t.hover);
            }
            crate::icons::paint_icon(ui.painter(), Rect::from_center_size(at.center(), vec2(18.0, 18.0)), "dots", 1.0);
            response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, tr!("witness.more_tools")));
            if response.backing_on_hover_text(tr!("witness.more_tools")).clicked() {
                more = Some(at);
            }
        }
        for (button, (answer, _, enabled)) in answers.iter().zip(&hand.answers) {
            let at = next(button.width(ctx), dock::STAGE_HEIGHT);
            crate::scenario::publish_target(&format!("witness:hand:{}", answer.key()), at);
            if button.show(ui, at).clicked() && *enabled {
                answered = Some(*answer);
            }
        }
    });
    if cleared {
        let _ = app.run("select.clear", json!({}));
    }
    if let Some((item, at)) = started {
        start(app, &item, at);
    }
    if let Some(at) = more {
        if app.session.has_selection() {
            crate::quick_menu::open(app, at.center_top());
        } else {
            app.ui.ribbon_open = true;
        }
    }
    match answered {
        Some(Answer::Dialog(action)) => app.viewport.corner = Some(action),
        Some(Answer::FinishTool) => crate::toolbar::finish_tool(app),
        Some(Answer::FinishSketch) => app.start_pinned("sketch.finish", None),
        Some(Answer::CancelSketch) => app.start_pinned("sketch.cancel", None),
        None => {}
    }
}

fn start(app: &mut SolveApp, item: &Item, at: Rect) {
    if item.id == "drawing.create" {
        // The Drawing workspace asks for the sheet.
        if let Err(reason) = crate::workspace::enter(app, "drawing") {
            app.set_status(reason, true);
        }
        return;
    }
    crate::context_menu::run_item(app, item, at.center_top());
}

// ---------------------------------------------------------------------------------------------
// Taking the layout up and putting it down
// ---------------------------------------------------------------------------------------------

/// The view moves as in Blender: middle drag orbits, Shift+middle pans, the number keys are the
/// standard views.
const NAVIGATION: &str = "blender";
const THEME: &str = "witness-light";
const FONT: &str = crate::fonts::JETBRAINS_MONO;

/// The layout changed from `before` to `after`. The look and the navigation that belong to the
/// Witness layout come with it where the user has the default, and go with it: a choice the user
/// made is never changed.
pub(crate) fn changed(app: &mut SolveApp, before: LayoutMode, after: LayoutMode) {
    if before == after {
        return;
    }
    if after == LayoutMode::Witness {
        take_up(app);
    } else if before == LayoutMode::Witness {
        put_down(app);
    }
}

/// The settings a fresh installation starts with.
pub fn first_run(app: &mut SolveApp) {
    if app.policy.locks("layout") {
        return;
    }
    let before = app.ui.layout;
    app.preferences.layout = LayoutMode::Witness;
    app.ui.layout = LayoutMode::Witness;
    changed(app, before, LayoutMode::Witness);
}

fn take_up(app: &mut SolveApp) {
    let defaults = crate::prefs::Prefs::default();
    let locked = |name: &str| app.policy.locks(name);
    let (theme_locked, font_locked) = (locked("theme") || locked("theme_follow"), locked("ui_font"));
    let p = &mut app.preferences;
    let mut applied = Vec::new();
    if !theme_locked && p.theme == defaults.theme && p.theme_follow.is_empty() {
        p.theme = THEME.into();
        applied.push("theme".to_owned());
    }
    if !font_locked && p.ui_font.trim().is_empty() {
        p.ui_font = FONT.into();
        applied.push("ui_font".to_owned());
    }
    if p.nav == defaults.nav {
        crate::prefs::choose_nav_preset(p, crate::prefs::nav_preset(NAVIGATION));
        applied.push("nav".to_owned());
    }
    if p.keyboard_profile == defaults.keyboard_profile {
        p.keyboard_profile = NAVIGATION.into();
        applied.push("keyboard_profile".to_owned());
    }
    if !p.history_in_browser {
        app.shell.witness.dock = Some("under_browser");
        applied.push("history".to_owned());
    }
    app.preferences.witness_applied = applied;
}

fn put_down(app: &mut SolveApp) {
    let defaults = crate::prefs::Prefs::default();
    let p = &mut app.preferences;
    for name in std::mem::take(&mut p.witness_applied) {
        match name.as_str() {
            "theme" if p.theme == THEME => p.theme.clone_from(&defaults.theme),
            "ui_font" if p.ui_font == FONT => p.ui_font.clone_from(&defaults.ui_font),
            "nav" if p.nav == NAVIGATION => crate::prefs::choose_nav_preset(p, crate::prefs::nav_preset(&defaults.nav)),
            "keyboard_profile" if p.keyboard_profile == NAVIGATION => p.keyboard_profile.clone_from(&defaults.keyboard_profile),
            "history" => app.shell.witness.dock = Some("bottom"),
            _ => {}
        }
    }
    app.shell.witness.hand = None;
}

/// Dock the history where the layout has it, once the panels are there.
pub(crate) fn tick(app: &mut SolveApp) {
    if app.universal_panel_frame().is_none() {
        return;
    }
    if let Some(dock) = app.shell.witness.dock.take()
        && let Err(reason) = app.run("view.history_layout", json!({"dock": dock}))
    {
        log::warn!("witness layout: the history stays where it is: {reason}");
    }
}

/// Where a command's window opens: beside the panels at the left, as the next step of the list.
pub(crate) fn dialog_space(app: &SolveApp, mut placement: Rect) -> Rect {
    let gap = Container::for_layout(app.ui.layout, Surface::Feature).gap();
    let right = crate::shell::left_panels(app).iter().map(Rect::right).fold(placement.left(), f32::max);
    if right + gap < placement.center().x {
        placement.min.x = right + gap;
    }
    placement
}

#[cfg(test)]
#[path = "witness_tests.rs"]
mod tests;
