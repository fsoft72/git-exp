use crate::i18n::tr;
use crate::state::AppState;
use crate::theme::{Codicon, pal, codicon_button};
use egui::{RichText, Stroke};

pub fn render_output_panel(ctx: &egui::Context, state: &mut AppState) {
    if !state.settings.show_output_panel {
        return;
    }
    let lang = state.settings.language;

    egui::TopBottomPanel::bottom("vscode_git_output_drawer")
        .resizable(true)
        .default_height(185.0)
        .height_range(90.0..=450.0)
        .frame(
            egui::Frame::NONE
                .fill(pal().sidebar_bg)
                .stroke(Stroke::new(1.0_f32, pal().border))
                .inner_margin(egui::Margin::symmetric(10, 4)),
        )
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("OUTPUT - Git")
                        .size(11.0)
                        .strong()
                        .color(pal().text_bright),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if codicon_button(ui, Codicon::Close, tr(lang, "Close Panel", "Chiudi Pannello")) {
                        state.settings.show_output_panel = false;
                        state.settings.save();
                    }
                    if ui
                        .small_button(
                            RichText::new(tr(lang, "Clear", "Pulisci"))
                                .size(11.0)
                                .color(pal().text_muted),
                        )
                        .on_hover_text(tr(lang, "Clear Git Output Log", "Pulisci Log Output Git"))
                        .clicked()
                    {
                        state.git_logs.clear();
                    }
                });
            });
            ui.separator();

            egui::ScrollArea::vertical()
                .id_salt("git_output_log_scroll")
                .stick_to_bottom(true)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    for entry in &state.git_logs {
                        let status_col = if entry.exit_code == 0 {
                            pal().text_muted
                        } else {
                            pal().error_red
                        };
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(format!("[{}]", entry.timestamp))
                                    .monospace()
                                    .size(11.0)
                                    .color(pal().text_dim),
                            );
                            ui.label(
                                RichText::new(format!("> {}", entry.command_line))
                                    .monospace()
                                    .size(11.5)
                                    .color(pal().text_primary),
                            )
                            .on_hover_text(&entry.stdout_preview);
                            ui.label(
                                RichText::new(format!(
                                    "[{}ms, exit={}]",
                                    entry.duration_ms, entry.exit_code
                                ))
                                .monospace()
                                .size(11.0)
                                .color(status_col),
                            );
                        });
                        if !entry.stderr.trim().is_empty() {
                            ui.label(
                                RichText::new(entry.stderr.trim())
                                    .monospace()
                                    .size(11.0)
                                    .color(pal().error_red),
                            );
                        }
                    }
                });
        });
}
