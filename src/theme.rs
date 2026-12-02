use egui::{
    Color32, CornerRadius, FontFamily, FontId, Pos2, Rect, RichText, Sense, Stroke, Style,
    TextStyle, Vec2, Visuals,
};
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, Ordering};

/// Color scheme of the whole UI.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ThemeMode {
    #[default]
    Dark,
    Light,
}

impl ThemeMode {
    /// Returns the opposite mode (Dark <-> Light).
    pub fn toggled(self) -> Self {
        match self {
            Self::Dark => Self::Light,
            Self::Light => Self::Dark,
        }
    }
}

/// Every color used by the UI, one instance per `ThemeMode`.
#[allow(dead_code)]
#[derive(Debug, Clone, Copy)]
pub struct Palette {
    // --- Main surfaces ---
    pub activity_bar_bg: Color32,
    pub sidebar_bg: Color32,
    pub sidebar_header_bg: Color32,
    pub editor_bg: Color32,
    pub editor_tab_bar_bg: Color32,
    pub editor_tab_active_bg: Color32,
    pub editor_tab_inactive_bg: Color32,
    pub status_bar_bg: Color32,
    pub quick_pick_bg: Color32,
    pub faint_bg: Color32,
    pub info_banner_bg: Color32,

    // --- Borders and separators ---
    pub border: Color32,
    pub focus_border: Color32,
    pub input_bg: Color32,
    pub input_border: Color32,
    pub widget_bg: Color32,
    pub widget_hover_bg: Color32,
    pub widget_border: Color32,

    // --- List selection and hover ---
    pub list_hover_bg: Color32,
    pub list_active_selection_bg: Color32,
    pub list_inactive_selection_bg: Color32,

    // --- Primary buttons (Commit / Sync) ---
    pub accent_blue: Color32,
    pub accent_blue_hover: Color32,
    pub badge_bg: Color32,
    pub activity_badge_bg: Color32,

    // --- Text ---
    pub text_primary: Color32,
    pub text_bright: Color32,
    pub text_muted: Color32,
    pub text_dim: Color32,

    // --- Git decorations (gitDecoration.*) ---
    pub git_modified: Color32,
    pub git_added: Color32,
    pub git_untracked: Color32,
    pub git_deleted: Color32,
    pub git_conflict: Color32,
    pub git_ignored: Color32,

    // --- Diff viewer (diffEditor.*) ---
    pub diff_insert_line_bg: Color32,
    pub diff_delete_line_bg: Color32,
    pub diff_insert_gutter_bg: Color32,
    pub diff_delete_gutter_bg: Color32,
    pub diff_hunk_header_bg: Color32,
    pub diff_empty_fill_bg: Color32,
    pub diff_selected_line_bg: Color32,

    // --- Warnings / errors ---
    pub warning_yellow: Color32,
    pub error_red: Color32,

    // --- Ref pills of the graph (background, text) ---
    pub ref_local_bg: Color32,
    pub ref_local_fg: Color32,
    pub ref_remote_bg: Color32,
    pub ref_remote_fg: Color32,
    pub ref_tag_bg: Color32,
    pub ref_tag_fg: Color32,

    // --- Source Control Graph lanes ---
    pub graph_lanes: [Color32; 6],

    /// Name of the syntect theme used to highlight code in the diff viewer.
    pub syntect_theme: &'static str,
}

/// VS Code "Dark Modern" palette.
pub const DARK_PALETTE: Palette = Palette {
    activity_bar_bg: Color32::from_rgb(0x18, 0x18, 0x18),
    sidebar_bg: Color32::from_rgb(0x1E, 0x1E, 0x1E),
    sidebar_header_bg: Color32::from_rgb(0x1E, 0x1E, 0x1E),
    editor_bg: Color32::from_rgb(0x22, 0x22, 0x22),
    editor_tab_bar_bg: Color32::from_rgb(0x18, 0x18, 0x18),
    editor_tab_active_bg: Color32::from_rgb(0x22, 0x22, 0x22),
    editor_tab_inactive_bg: Color32::from_rgb(0x18, 0x18, 0x18),
    status_bar_bg: Color32::from_rgb(0x18, 0x18, 0x18),
    quick_pick_bg: Color32::from_rgb(0x25, 0x25, 0x26),
    faint_bg: Color32::from_rgb(0x22, 0x22, 0x22),
    info_banner_bg: Color32::from_rgb(0x1B, 0x22, 0x28),

    border: Color32::from_rgb(0x33, 0x33, 0x37),
    focus_border: Color32::from_rgb(0x00, 0x78, 0xD4),
    input_bg: Color32::from_rgb(0x2D, 0x2D, 0x30),
    input_border: Color32::from_rgb(0x55, 0x55, 0x5C),
    widget_bg: Color32::from_rgb(0x3A, 0x3A, 0x40),
    widget_hover_bg: Color32::from_rgb(0x48, 0x48, 0x50),
    widget_border: Color32::from_rgb(0x7A, 0x7A, 0x85),

    list_hover_bg: Color32::from_rgb(0x2E, 0x31, 0x33),
    list_active_selection_bg: Color32::from_rgb(0x09, 0x47, 0x71),
    list_inactive_selection_bg: Color32::from_rgb(0x37, 0x37, 0x3D),

    accent_blue: Color32::from_rgb(0x00, 0x78, 0xD4),
    accent_blue_hover: Color32::from_rgb(0x10, 0x84, 0xDF),
    badge_bg: Color32::from_rgb(0x4D, 0x4D, 0x4D),
    activity_badge_bg: Color32::from_rgb(0x00, 0x78, 0xD4),

    text_primary: Color32::from_rgb(0xD4, 0xD4, 0xD4),
    text_bright: Color32::from_rgb(0xFF, 0xFF, 0xFF),
    text_muted: Color32::from_rgb(0x9E, 0x9E, 0x9E),
    text_dim: Color32::from_rgb(0x80, 0x80, 0x80),

    git_modified: Color32::from_rgb(0xE2, 0xC0, 0x8D),
    git_added: Color32::from_rgb(0x73, 0xC9, 0x91),
    git_untracked: Color32::from_rgb(0x73, 0xC9, 0x91),
    git_deleted: Color32::from_rgb(0xC7, 0x4E, 0x39),
    git_conflict: Color32::from_rgb(0xE4, 0x67, 0x6B),
    git_ignored: Color32::from_rgb(0x8C, 0x8C, 0x8C),

    diff_insert_line_bg: Color32::from_rgba_premultiplied(35, 78, 42, 95),
    diff_delete_line_bg: Color32::from_rgba_premultiplied(90, 30, 30, 95),
    diff_insert_gutter_bg: Color32::from_rgba_premultiplied(46, 160, 67, 70),
    diff_delete_gutter_bg: Color32::from_rgba_premultiplied(248, 81, 73, 70),
    diff_hunk_header_bg: Color32::from_rgb(0x26, 0x29, 0x2E),
    diff_empty_fill_bg: Color32::from_rgb(0x18, 0x18, 0x18),
    diff_selected_line_bg: Color32::from_rgba_premultiplied(0, 120, 212, 75),

    warning_yellow: Color32::from_rgb(0xCC, 0xA7, 0x00),
    error_red: Color32::from_rgb(0xF1, 0x4C, 0x4C),

    ref_local_bg: Color32::from_rgb(0x2D, 0x4F, 0x67),
    ref_local_fg: Color32::from_rgb(0xFF, 0xFF, 0xFF),
    ref_remote_bg: Color32::from_rgb(0x3B, 0x2E, 0x58),
    ref_remote_fg: Color32::from_rgb(0xD9, 0xC2, 0xFF),
    ref_tag_bg: Color32::from_rgb(0x4D, 0x41, 0x23),
    ref_tag_fg: Color32::from_rgb(0xE2, 0xC0, 0x8D),

    graph_lanes: [
        Color32::from_rgb(0xFF, 0xB0, 0x00), // Gold
        Color32::from_rgb(0xDC, 0x26, 0x7F), // Magenta
        Color32::from_rgb(0x99, 0x4F, 0x00), // Dark amber
        Color32::from_rgb(0x40, 0xB0, 0xA6), // Teal
        Color32::from_rgb(0xB6, 0x6D, 0xFF), // Purple
        Color32::from_rgb(0x00, 0x78, 0xD4), // VS Code blue
    ],

    syntect_theme: "base16-ocean.dark",
};

/// VS Code "Light Modern" palette.
pub const LIGHT_PALETTE: Palette = Palette {
    activity_bar_bg: Color32::from_rgb(0xF8, 0xF8, 0xF8),
    sidebar_bg: Color32::from_rgb(0xF8, 0xF8, 0xF8),
    sidebar_header_bg: Color32::from_rgb(0xF8, 0xF8, 0xF8),
    editor_bg: Color32::from_rgb(0xFF, 0xFF, 0xFF),
    editor_tab_bar_bg: Color32::from_rgb(0xF8, 0xF8, 0xF8),
    editor_tab_active_bg: Color32::from_rgb(0xFF, 0xFF, 0xFF),
    editor_tab_inactive_bg: Color32::from_rgb(0xF8, 0xF8, 0xF8),
    status_bar_bg: Color32::from_rgb(0xF8, 0xF8, 0xF8),
    quick_pick_bg: Color32::from_rgb(0xFF, 0xFF, 0xFF),
    faint_bg: Color32::from_rgb(0xF3, 0xF3, 0xF3),
    info_banner_bg: Color32::from_rgb(0xE6, 0xF0, 0xF8),

    border: Color32::from_rgb(0xE0, 0xE0, 0xE0),
    focus_border: Color32::from_rgb(0x00, 0x5F, 0xB8),
    input_bg: Color32::from_rgb(0xFF, 0xFF, 0xFF),
    input_border: Color32::from_rgb(0xCE, 0xCE, 0xCE),
    widget_bg: Color32::from_rgb(0xE4, 0xE4, 0xE4),
    widget_hover_bg: Color32::from_rgb(0xD6, 0xD6, 0xD6),
    widget_border: Color32::from_rgb(0x8A, 0x8A, 0x8A),

    list_hover_bg: Color32::from_rgb(0xE8, 0xE8, 0xE8),
    list_active_selection_bg: Color32::from_rgb(0xCC, 0xE4, 0xF7),
    list_inactive_selection_bg: Color32::from_rgb(0xE4, 0xE6, 0xF1),

    accent_blue: Color32::from_rgb(0x00, 0x5F, 0xB8),
    accent_blue_hover: Color32::from_rgb(0x02, 0x58, 0xA8),
    badge_bg: Color32::from_rgb(0xCC, 0xCC, 0xCC),
    activity_badge_bg: Color32::from_rgb(0x00, 0x5F, 0xB8),

    text_primary: Color32::from_rgb(0x3B, 0x3B, 0x3B),
    text_bright: Color32::from_rgb(0x00, 0x00, 0x00),
    text_muted: Color32::from_rgb(0x61, 0x61, 0x61),
    text_dim: Color32::from_rgb(0x8B, 0x8B, 0x8B),

    git_modified: Color32::from_rgb(0x89, 0x55, 0x03),
    git_added: Color32::from_rgb(0x58, 0x7C, 0x0C),
    git_untracked: Color32::from_rgb(0x00, 0x71, 0x00),
    git_deleted: Color32::from_rgb(0xAD, 0x07, 0x07),
    git_conflict: Color32::from_rgb(0xAD, 0x07, 0x07),
    git_ignored: Color32::from_rgb(0x8E, 0x8E, 0x90),

    // Premultiplied colors blended over the white editor background
    diff_insert_line_bg: Color32::from_rgba_premultiplied(20, 45, 25, 45),
    diff_delete_line_bg: Color32::from_rgba_premultiplied(45, 10, 10, 45),
    diff_insert_gutter_bg: Color32::from_rgba_premultiplied(25, 90, 35, 70),
    diff_delete_gutter_bg: Color32::from_rgba_premultiplied(110, 25, 25, 70),
    diff_hunk_header_bg: Color32::from_rgb(0xE8, 0xEE, 0xF4),
    diff_empty_fill_bg: Color32::from_rgb(0xF0, 0xF0, 0xF0),
    diff_selected_line_bg: Color32::from_rgba_premultiplied(0, 40, 90, 50),

    warning_yellow: Color32::from_rgb(0xBF, 0x88, 0x03),
    error_red: Color32::from_rgb(0xE5, 0x14, 0x00),

    ref_local_bg: Color32::from_rgb(0xD4, 0xE6, 0xF5),
    ref_local_fg: Color32::from_rgb(0x0B, 0x3D, 0x66),
    ref_remote_bg: Color32::from_rgb(0xE8, 0xDD, 0xF7),
    ref_remote_fg: Color32::from_rgb(0x4B, 0x2A, 0x80),
    ref_tag_bg: Color32::from_rgb(0xF5, 0xEA, 0xCC),
    ref_tag_fg: Color32::from_rgb(0x6E, 0x48, 0x00),

    graph_lanes: [
        Color32::from_rgb(0xD1, 0x8F, 0x00), // Gold
        Color32::from_rgb(0xC0, 0x1C, 0x6E), // Magenta
        Color32::from_rgb(0x99, 0x4F, 0x00), // Dark amber
        Color32::from_rgb(0x1F, 0x8F, 0x86), // Teal
        Color32::from_rgb(0x8A, 0x3F, 0xD6), // Purple
        Color32::from_rgb(0x00, 0x5F, 0xB8), // VS Code blue
    ],

    syntect_theme: "InspiredGitHub",
};

/// `true` when the light palette is active. Set only by `VsCodeTheme::apply`.
static LIGHT_MODE: AtomicBool = AtomicBool::new(false);

/// Returns the palette of the theme currently applied (dark by default).
pub fn pal() -> &'static Palette {
    if LIGHT_MODE.load(Ordering::Relaxed) {
        &LIGHT_PALETTE
    } else {
        &DARK_PALETTE
    }
}

/// VS Code look and feel (Dark Modern / Light Modern) + native Git extension colors.
pub struct VsCodeTheme;

impl VsCodeTheme {
    /// Applies the VS Code theme of the given `mode` to the `egui` context and
    /// makes `pal()` return the matching palette.
    pub fn apply(ctx: &egui::Context, mode: ThemeMode) {
        LIGHT_MODE.store(mode == ThemeMode::Light, Ordering::Relaxed);
        let p = pal();

        let mut visuals = match mode {
            ThemeMode::Dark => Visuals::dark(),
            ThemeMode::Light => Visuals::light(),
        };

        visuals.panel_fill = p.sidebar_bg;
        visuals.window_fill = p.quick_pick_bg;
        visuals.faint_bg_color = p.faint_bg;
        visuals.extreme_bg_color = p.input_bg;
        visuals.code_bg_color = p.editor_bg;
        visuals.override_text_color = None;

        visuals.window_stroke = Stroke::new(1.0_f32, p.border);
        visuals.window_corner_radius = CornerRadius::same(4);
        visuals.slider_trailing_fill = true;

        visuals.selection.bg_fill = p.accent_blue;
        visuals.selection.stroke = Stroke::new(1.5_f32, Color32::WHITE);

        visuals.widgets.noninteractive.bg_fill = p.sidebar_bg;
        visuals.widgets.noninteractive.weak_bg_fill = p.sidebar_bg;
        visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
        visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, p.border);
        visuals.widgets.noninteractive.corner_radius = CornerRadius::same(3);

        // Interactive controls at rest (Checkbox, RadioButton, Slider rail/knob, DragValue)
        visuals.widgets.inactive.bg_fill = p.widget_bg;
        visuals.widgets.inactive.weak_bg_fill = p.input_bg;
        visuals.widgets.inactive.fg_stroke = Stroke::new(1.5_f32, p.text_bright);
        visuals.widgets.inactive.bg_stroke = Stroke::new(1.2_f32, p.widget_border);
        visuals.widgets.inactive.corner_radius = CornerRadius::same(3);

        visuals.widgets.hovered.bg_fill = p.widget_hover_bg;
        visuals.widgets.hovered.weak_bg_fill = p.list_hover_bg;
        visuals.widgets.hovered.fg_stroke = Stroke::new(1.8_f32, p.text_bright);
        visuals.widgets.hovered.bg_stroke = Stroke::new(1.3_f32, p.focus_border);
        visuals.widgets.hovered.corner_radius = CornerRadius::same(3);

        visuals.widgets.active.bg_fill = p.accent_blue;
        visuals.widgets.active.weak_bg_fill = p.list_active_selection_bg;
        visuals.widgets.active.fg_stroke = Stroke::new(2.0_f32, p.text_bright);
        visuals.widgets.active.bg_stroke = Stroke::new(1.5_f32, p.focus_border);
        visuals.widgets.active.corner_radius = CornerRadius::same(3);

        visuals.widgets.open.bg_fill = p.widget_bg;
        visuals.widgets.open.weak_bg_fill = p.list_hover_bg;
        visuals.widgets.open.fg_stroke = Stroke::new(1.5_f32, p.text_bright);
        visuals.widgets.open.bg_stroke = Stroke::new(1.2_f32, p.focus_border);
        visuals.widgets.open.corner_radius = CornerRadius::same(3);

        let mut style = Style {
            visuals,
            ..Default::default()
        };

        style.spacing.item_spacing = egui::vec2(6.0, 2.0);
        style.spacing.window_margin = egui::Margin::same(8);
        style.spacing.button_padding = egui::vec2(6.0, 3.0);
        style.spacing.indent = 14.0;
        style.spacing.slider_width = 160.0;
        style.spacing.scroll = egui::style::ScrollStyle::solid();
        style.spacing.scroll.bar_width = 8.0;

        style.text_styles.insert(
            TextStyle::Body,
            FontId::new(13.0, FontFamily::Proportional),
        );
        style.text_styles.insert(
            TextStyle::Button,
            FontId::new(12.5, FontFamily::Proportional),
        );
        style.text_styles.insert(
            TextStyle::Small,
            FontId::new(11.0, FontFamily::Proportional),
        );
        style.text_styles.insert(
            TextStyle::Monospace,
            FontId::new(12.5, FontFamily::Monospace),
        );
        style.text_styles.insert(
            TextStyle::Heading,
            FontId::new(11.0, FontFamily::Proportional),
        );

        ctx.set_style(style);
    }
}

/// Icone vettoriali Codicons di VS Code disegnate direttamente con `egui::Painter`
/// (nessuna dipendenza da font Unicode di sistema, zero quadratini "tofu").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Codicon {
    Check,
    Refresh,
    MoreHorizontal,
    ListFlat,
    ListTree,
    ChevronDown,
    ChevronRight,
    Plus,
    Minus,
    Discard,
    OpenFile,
    Folder,
    FolderOpened,
    FileCode,
    GitBranch,
    CloudUpload,
    Sync,
    ArrowUp,
    ArrowDown,
    SplitHorizontal,
    DiffInline,
    Tag,
    Archive,
    Trash,
    Close,
    Save,
    Warning,
}

/// Disegna un'icona vettoriale `Codicon` centrata dentro `rect`.
pub fn paint_codicon(painter: &egui::Painter, rect: Rect, icon: Codicon, color: Color32) {
    let c = rect.center();
    let stroke = Stroke::new(1.5_f32, color);
    let bold_stroke = Stroke::new(1.8_f32, color);

    match icon {
        Codicon::Check => {
            // Spunta `✓` stile VS Code Codicon `check`
            let p1 = Pos2::new(c.x - 5.0, c.y + 0.5);
            let p2 = Pos2::new(c.x - 1.5, c.y + 4.0);
            let p3 = Pos2::new(c.x + 5.5, c.y - 4.0);
            painter.line_segment([p1, p2], bold_stroke);
            painter.line_segment([p2, p3], bold_stroke);
        }
        Codicon::Refresh | Codicon::Sync => {
            // Freccia circolare Refresh
            let r = 5.0_f32;
            let n = 14;
            let start_ang = -std::f32::consts::FRAC_PI_4;
            let end_ang = std::f32::consts::PI * 1.35;
            let mut pts = Vec::with_capacity(n + 1);
            for i in 0..=n {
                let t = i as f32 / n as f32;
                let a = start_ang + t * (end_ang - start_ang);
                pts.push(Pos2::new(c.x + r * a.cos(), c.y + r * a.sin()));
            }
            for w in pts.windows(2) {
                painter.line_segment([w[0], w[1]], stroke);
            }
            // Punta della freccia in alto a destra
            let tip = Pos2::new(c.x + r * start_ang.cos(), c.y + r * start_ang.sin());
            painter.line_segment([tip, Pos2::new(tip.x - 3.5, tip.y - 0.5)], stroke);
            painter.line_segment([tip, Pos2::new(tip.x + 0.5, tip.y - 3.5)], stroke);
        }
        Codicon::MoreHorizontal => {
            // Tre puntini `...`
            painter.circle_filled(Pos2::new(c.x - 4.5, c.y), 1.3, color);
            painter.circle_filled(Pos2::new(c.x, c.y), 1.3, color);
            painter.circle_filled(Pos2::new(c.x + 4.5, c.y), 1.3, color);
        }
        Codicon::ListFlat => {
            // Icona List View (3 righe orizzontali con bullet)
            for dy in [-4.0_f32, 0.0, 4.0] {
                painter.circle_filled(Pos2::new(c.x - 5.5, c.y + dy), 1.0, color);
                painter.line_segment(
                    [
                        Pos2::new(c.x - 2.5, c.y + dy),
                        Pos2::new(c.x + 6.0, c.y + dy),
                    ],
                    stroke,
                );
            }
        }
        Codicon::ListTree => {
            // Icona Tree View (struttura gerarchica ad albero)
            painter.line_segment(
                [Pos2::new(c.x - 6.0, c.y - 4.5), Pos2::new(c.x + 2.0, c.y - 4.5)],
                stroke,
            );
            painter.line_segment(
                [Pos2::new(c.x - 4.0, c.y - 4.5), Pos2::new(c.x - 4.0, c.y + 4.5)],
                stroke,
            );
            painter.line_segment(
                [Pos2::new(c.x - 4.0, c.y), Pos2::new(c.x + 5.5, c.y)],
                stroke,
            );
            painter.line_segment(
                [Pos2::new(c.x - 4.0, c.y + 4.5), Pos2::new(c.x + 5.5, c.y + 4.5)],
                stroke,
            );
        }
        Codicon::ChevronDown => {
            // Freccia `▾`
            let p1 = Pos2::new(c.x - 4.0, c.y - 1.8);
            let p2 = Pos2::new(c.x, c.y + 2.2);
            let p3 = Pos2::new(c.x + 4.0, c.y - 1.8);
            painter.line_segment([p1, p2], stroke);
            painter.line_segment([p2, p3], stroke);
        }
        Codicon::ChevronRight => {
            // Freccia `▸`
            let p1 = Pos2::new(c.x - 1.8, c.y - 4.0);
            let p2 = Pos2::new(c.x + 2.2, c.y);
            let p3 = Pos2::new(c.x - 1.8, c.y + 4.0);
            painter.line_segment([p1, p2], stroke);
            painter.line_segment([p2, p3], stroke);
        }
        Codicon::Plus => {
            painter.line_segment(
                [Pos2::new(c.x - 4.5, c.y), Pos2::new(c.x + 4.5, c.y)],
                bold_stroke,
            );
            painter.line_segment(
                [Pos2::new(c.x, c.y - 4.5), Pos2::new(c.x, c.y + 4.5)],
                bold_stroke,
            );
        }
        Codicon::Minus => {
            painter.line_segment(
                [Pos2::new(c.x - 4.5, c.y), Pos2::new(c.x + 4.5, c.y)],
                bold_stroke,
            );
        }
        Codicon::Discard => {
            // Freccia curva Undo / Discard Changes di VS Code
            let tip = Pos2::new(c.x - 4.5, c.y - 2.0);
            painter.line_segment([tip, Pos2::new(tip.x + 3.2, tip.y - 2.8)], stroke);
            painter.line_segment([tip, Pos2::new(tip.x + 3.2, tip.y + 2.8)], stroke);
            painter.line_segment([tip, Pos2::new(c.x + 2.0, tip.y)], stroke);
            painter.line_segment(
                [Pos2::new(c.x + 2.0, tip.y), Pos2::new(c.x + 4.5, c.y + 1.0)],
                stroke,
            );
            painter.line_segment(
                [Pos2::new(c.x + 4.5, c.y + 1.0), Pos2::new(c.x + 2.0, c.y + 4.5)],
                stroke,
            );
            painter.line_segment(
                [Pos2::new(c.x + 2.0, c.y + 4.5), Pos2::new(c.x - 3.0, c.y + 4.5)],
                stroke,
            );
        }
        Codicon::OpenFile | Codicon::FileCode => {
            // Pagina documento con angolo piegato
            let l = c.x - 4.5;
            let r = c.x + 4.5;
            let t = c.y - 5.5;
            let b = c.y + 5.5;
            let fold = 3.0;
            painter.line_segment([Pos2::new(l, t), Pos2::new(r - fold, t)], stroke);
            painter.line_segment([Pos2::new(r - fold, t), Pos2::new(r, t + fold)], stroke);
            painter.line_segment([Pos2::new(r, t + fold), Pos2::new(r, b)], stroke);
            painter.line_segment([Pos2::new(r, b), Pos2::new(l, b)], stroke);
            painter.line_segment([Pos2::new(l, b), Pos2::new(l, t)], stroke);
        }
        Codicon::Folder | Codicon::FolderOpened => {
            let r = Rect::from_center_size(Pos2::new(c.x, c.y + 0.5), Vec2::new(11.0, 8.5));
            painter.rect_stroke(r, CornerRadius::same(1), stroke, egui::StrokeKind::Inside);
            painter.line_segment(
                [
                    Pos2::new(r.left(), r.top() - 1.5),
                    Pos2::new(r.left() + 4.5, r.top() - 1.5),
                ],
                stroke,
            );
        }
        Codicon::GitBranch => {
            // Icona Git Branch per Status Bar e Quick Pick
            let top_n = Pos2::new(c.x - 3.5, c.y - 4.5);
            let bot_n = Pos2::new(c.x - 3.5, c.y + 4.5);
            let right_n = Pos2::new(c.x + 3.5, c.y - 1.5);
            painter.circle_stroke(top_n, 1.7, stroke);
            painter.circle_stroke(bot_n, 1.7, stroke);
            painter.circle_stroke(right_n, 1.7, stroke);
            painter.line_segment(
                [Pos2::new(top_n.x, top_n.y + 1.8), Pos2::new(bot_n.x, bot_n.y - 1.8)],
                stroke,
            );
            painter.line_segment(
                [Pos2::new(bot_n.x, c.y + 1.5), Pos2::new(right_n.x, c.y + 1.5)],
                stroke,
            );
            painter.line_segment(
                [
                    Pos2::new(right_n.x, c.y + 1.5),
                    Pos2::new(right_n.x, right_n.y + 1.8),
                ],
                stroke,
            );
        }
        Codicon::CloudUpload => {
            // Nuvola / Freccia su
            let base = Rect::from_center_size(Pos2::new(c.x, c.y + 1.0), Vec2::new(11.0, 6.0));
            painter.rect_stroke(base, CornerRadius::same(3), stroke, egui::StrokeKind::Inside);
            painter.circle_stroke(Pos2::new(c.x - 1.0, c.y - 2.0), 3.0, stroke);
        }
        Codicon::ArrowUp => {
            let top = Pos2::new(c.x, c.y - 4.5);
            let bot = Pos2::new(c.x, c.y + 4.5);
            painter.line_segment([top, bot], stroke);
            painter.line_segment([top, Pos2::new(c.x - 3.5, c.y - 1.0)], stroke);
            painter.line_segment([top, Pos2::new(c.x + 3.5, c.y - 1.0)], stroke);
        }
        Codicon::ArrowDown => {
            let top = Pos2::new(c.x, c.y - 4.5);
            let bot = Pos2::new(c.x, c.y + 4.5);
            painter.line_segment([top, bot], stroke);
            painter.line_segment([bot, Pos2::new(c.x - 3.5, c.y + 1.0)], stroke);
            painter.line_segment([bot, Pos2::new(c.x + 3.5, c.y + 1.0)], stroke);
        }
        Codicon::SplitHorizontal => {
            let r = Rect::from_center_size(c, Vec2::new(11.0, 9.0));
            painter.rect_stroke(r, CornerRadius::same(1), stroke, egui::StrokeKind::Inside);
            painter.line_segment(
                [Pos2::new(c.x, r.top()), Pos2::new(c.x, r.bottom())],
                stroke,
            );
        }
        Codicon::DiffInline => {
            let r = Rect::from_center_size(c, Vec2::new(11.0, 9.0));
            painter.rect_stroke(r, CornerRadius::same(1), stroke, egui::StrokeKind::Inside);
            painter.line_segment(
                [Pos2::new(r.left() + 2.0, c.y - 1.5), Pos2::new(r.right() - 2.0, c.y - 1.5)],
                stroke,
            );
            painter.line_segment(
                [Pos2::new(r.left() + 2.0, c.y + 1.5), Pos2::new(r.right() - 2.0, c.y + 1.5)],
                stroke,
            );
        }
        Codicon::Tag => {
            let r = Rect::from_center_size(c, Vec2::new(9.0, 7.0));
            painter.rect_stroke(r, CornerRadius::same(2), stroke, egui::StrokeKind::Inside);
            painter.circle_filled(Pos2::new(r.left() + 2.5, c.y), 1.0, color);
        }
        Codicon::Archive => {
            let r = Rect::from_center_size(Pos2::new(c.x, c.y + 1.0), Vec2::new(10.0, 7.0));
            painter.rect_stroke(r, CornerRadius::same(1), stroke, egui::StrokeKind::Inside);
            let lid = Rect::from_center_size(Pos2::new(c.x, c.y - 3.5), Vec2::new(11.5, 2.5));
            painter.rect_stroke(lid, CornerRadius::same(1), stroke, egui::StrokeKind::Inside);
        }
        Codicon::Trash => {
            let r = Rect::from_center_size(Pos2::new(c.x, c.y + 1.0), Vec2::new(8.0, 8.0));
            painter.rect_stroke(r, CornerRadius::same(1), stroke, egui::StrokeKind::Inside);
            painter.line_segment(
                [Pos2::new(c.x - 5.0, c.y - 3.5), Pos2::new(c.x + 5.0, c.y - 3.5)],
                stroke,
            );
        }
        Codicon::Close => {
            painter.line_segment(
                [Pos2::new(c.x - 4.0, c.y - 4.0), Pos2::new(c.x + 4.0, c.y + 4.0)],
                stroke,
            );
            painter.line_segment(
                [Pos2::new(c.x + 4.0, c.y - 4.0), Pos2::new(c.x - 4.0, c.y + 4.0)],
                stroke,
            );
        }
        Codicon::Save => {
            let r = Rect::from_center_size(c, Vec2::new(10.0, 10.0));
            painter.rect_stroke(r, CornerRadius::same(1), stroke, egui::StrokeKind::Inside);
            let inner = Rect::from_center_size(Pos2::new(c.x, c.y - 2.0), Vec2::new(5.0, 3.5));
            painter.rect_stroke(inner, CornerRadius::ZERO, stroke, egui::StrokeKind::Inside);
        }
        Codicon::Warning => {
            let p1 = Pos2::new(c.x, c.y - 5.0);
            let p2 = Pos2::new(c.x - 5.0, c.y + 4.5);
            let p3 = Pos2::new(c.x + 5.0, c.y + 4.5);
            painter.line_segment([p1, p2], stroke);
            painter.line_segment([p2, p3], stroke);
            painter.line_segment([p3, p1], stroke);
            painter.line_segment([Pos2::new(c.x, c.y - 1.5), Pos2::new(c.x, c.y + 1.5)], stroke);
            painter.circle_filled(Pos2::new(c.x, c.y + 3.2), 0.9, color);
        }
    }
}

/// Alloca e disegna un'icona `Codicon` inline (non cliccabile, es. chevron o decorazione).
pub fn draw_inline_codicon(ui: &mut egui::Ui, icon: Codicon, size: f32, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    if ui.is_rect_visible(rect) {
        paint_codicon(ui.painter(), rect, icon, color);
    }
}

/// Bottone icona 20x20 per le toolbar e le righe della sidebar SCM.
pub fn codicon_button(ui: &mut egui::Ui, icon: Codicon, tooltip: &str) -> bool {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(20.0, 20.0), Sense::click());
    let hovered = resp.hovered();
    if ui.is_rect_visible(rect) {
        if hovered {
            ui.painter()
                .rect_filled(rect, CornerRadius::same(3), pal().list_hover_bg);
        }
        let fg = if hovered {
            pal().text_bright
        } else {
            pal().text_primary
        };
        paint_codicon(ui.painter(), rect, icon, fg);
    }
    resp.on_hover_text(tooltip).clicked()
}

/// Bottone con icona Codicon a sinistra + testo (es. bottone primario Commit / Sync / Publish).
pub fn codicon_text_button(
    ui: &mut egui::Ui,
    icon: Codicon,
    label: &str,
    bg_fill: Color32,
    fg_color: Color32,
    min_size: Vec2,
    corner_radius: CornerRadius,
) -> egui::Response {
    let font_id = FontId::new(12.5, FontFamily::Proportional);
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_string(), font_id, fg_color);
    let content_w = 16.0 + 5.0 + galley.size().x;
    let desired = Vec2::new(min_size.x.max(content_w + 14.0), min_size.y);
    let (rect, resp) = ui.allocate_exact_size(desired, Sense::click());

    if ui.is_rect_visible(rect) {
        let fill = if resp.hovered() && bg_fill == pal().accent_blue {
            pal().accent_blue_hover
        } else if resp.hovered() && bg_fill == Color32::TRANSPARENT {
            pal().list_hover_bg
        } else {
            bg_fill
        };
        if fill != Color32::TRANSPARENT {
            ui.painter().rect_filled(rect, corner_radius, fill);
        }

        let start_x = rect.center().x - content_w * 0.5;
        let icon_rect = Rect::from_center_size(
            Pos2::new(start_x + 8.0, rect.center().y),
            Vec2::new(16.0, 16.0),
        );
        paint_codicon(ui.painter(), icon_rect, icon, fg_color);

        let text_pos = Pos2::new(
            start_x + 16.0 + 5.0,
            rect.center().y - galley.size().y * 0.5,
        );
        ui.painter().galley(text_pos, galley, fg_color);
    }

    let _ = RichText::new(label); // keep import used
    resp
}

/// Disegna un badge circolare/arrotondato numerico stile VS Code (es. contatore modifiche).
pub fn draw_count_badge(ui: &mut egui::Ui, count: usize) {
    let text = count.to_string();
    let font_id = FontId::new(10.5, FontFamily::Proportional);
    let galley = ui
        .painter()
        .layout_no_wrap(text, font_id, pal().text_bright);
    let width = (galley.size().x + 10.0).max(18.0);
    let height = 16.0;
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::hover());
    if ui.is_rect_visible(rect) {
        ui.painter()
            .rect_filled(rect, CornerRadius::same(8), pal().badge_bg);
        let text_pos = egui::pos2(
            rect.center().x - galley.size().x * 0.5,
            rect.center().y - galley.size().y * 0.5,
        );
        ui.painter()
            .galley(text_pos, galley, pal().text_bright);
    }
}
