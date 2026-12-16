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
use crate::ui_kit::{Container, Item, LayoutMode, Surface};
use egui::{Rect, Sense, pos2, vec2};
use serde_json::json;
use solidcraft_theme::Tokens;

use crate::SolveApp;

mod card;
pub(crate) mod finish;
pub(crate) mod hand;
pub(crate) mod make;
pub(crate) mod sizes;
pub(crate) mod steps;

pub(crate) use hand::show as show_hand;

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
    /// The list of steps, as it was last drawn.
    pub steps: steps::State,
    /// The Sizes tab.
    pub sizes: sizes::State,
    /// The Finish stage's card.
    pub finish: finish::State,
    /// Where the first card under the row starts.
    pub corner: Option<egui::Pos2>,
    /// What the Make stage knows of the design.
    pub make: make::State,
    /// Extrude starts when the sketch is finished.
    pull: bool,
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

/// Whether the model is in front, in Render too: the bar has the tools and All tools the rest.
/// Drawing and a plugin's workspace keep their ribbon below the row of stages.
pub(crate) fn plain(app: &SolveApp) -> bool {
    on(app) && !crate::drawing_workspace::active(app) && !crate::workspace::sheet_scope(app) && crate::plugin_workspaces::active_id(app).is_none()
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
    if stage == Stage::Make {
        // The print check opens under the list of steps or parts.
        app.shell.witness.sizes.open = false;
        app.shell.witness.make.show_plate = self::stage(app) != Stage::Make;
    }
    let workspace = if stage == Stage::Finish { "render" } else { "design" };
    if stage != Stage::Draw && app.session.active_sketch.is_some() {
        crate::toolbar::finish_tool(app);
        app.start_pinned("sketch.finish", None);
        if app.session.active_sketch.is_some() {
            // The refusal is in the status line.
            return;
        }
    }
    if self::stage(app) == Stage::Make && stage != Stage::Make && !crate::drawing_workspace::active(app) {
        // The view had the whole plate in it.
        app.fit_view();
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

/// The row's three cards: All tools at the left, the stages, the views.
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
    // All tools and the five stages share what the views leave.
    let wanted = SIDE_WIDTH + STAGE_WIDTH * 5.0 + 4.0 * ROW_PADDING;
    let scale =
        if wanted > room { ((room - 4.0 * ROW_PADDING) / (wanted - 4.0 * ROW_PADDING)).clamp(STAGE_MIN_WIDTH / STAGE_WIDTH, 1.0) } else { 1.0 };
    let side = SIDE_WIDTH * scale + 2.0 * ROW_PADDING;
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
    app.shell.witness.corner = Some(row.tools.left_bottom() + vec2(0.0, crate::ui_kit::SHELL_GAP));
    // The whole toolbar, at the left.
    let inner = row.tools.shrink(ROW_PADDING);
    let width = inner.width();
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
        if button.show_stage(ui, at.shrink2(vec2(5.0, 0.0))).backing_on_hover_text(stage.tip()).clicked() {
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
    for (name, shown) in [("donate", &mut p.show_donate_button), ("discord", &mut p.show_discord_button)] {
        if std::mem::replace(shown, false) {
            applied.push(name.to_owned());
        }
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
            "donate" => p.show_donate_button = true,
            "discord" => p.show_discord_button = true,
            "history" => app.shell.witness.dock = Some("bottom"),
            _ => {}
        }
    }
    app.shell.witness.hand = None;
    app.shell.witness.sizes.open = false;
    app.shell.witness.finish = finish::State::default();
}

/// Dock the history where the layout has it, once the panels are there.
pub(crate) fn tick(app: &mut SolveApp) {
    if app.universal_panel_frame().is_none() {
        return;
    }
    if let Some(dock) = app.shell.witness.dock.take() {
        let placed = app.run("view.history_layout", json!({"dock": dock})).map(|_| ());
        let placed = if dock == "bottom" { placed } else { placed.and_then(|()| crate::panel_runtime::join_history_and_browser(app, steps::WIDTH)) };
        if let Err(reason) = placed {
            log::warn!("witness layout: the history stays where it is: {reason}");
        }
    }
    if app.shell.witness.pull && app.session.active_sketch.is_none() && app.dialog.is_none() {
        app.shell.witness.pull = false;
        app.start("solid.extrude");
    }
}

#[cfg(test)]
#[path = "witness_tests.rs"]
mod tests;
