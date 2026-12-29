use eframe::egui::{self, FontId, Margin, Stroke};

use crate::sim::ChipKind;
use crate::ui::theme::*;

pub fn draw_terminal(
    ui: &mut egui::Ui,
    chip: ChipKind,
    lines: &[String],
    input_buf: &mut String,
    on_submit: &mut Option<String>,
) {
    let title = match chip {
        ChipKind::Mda8086 => "MDA-8086 Serial Monitor Terminal",
        ChipKind::Mda8051 => "MDA-WinEMS51 Serial Monitor Terminal",
    };

    retro_panel_box(ui, title, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.label(egui::RichText::new("Quick:").size(10.5).color(TEXT_MUTED));
            for (lbl, cmd) in [
                ("G (Go)", "G"),
                ("T (Step)", "T"),
                ("R (Regs)", "R"),
                ("D (Dump)", "D"),
                ("CLS", "CLS"),
            ] {
                if retro_button(ui, lbl, false).clicked() {
                    *on_submit = Some(cmd.to_string());
                }
            }
        });

        ui.add_space(4.0);

        // Reserve exact space for the input prompt row + frame padding so the prompt never clips
        let input_row_h = 30.0_f32;
        let frame_pad = 16.0_f32;
        let term_h = (ui.available_height() - input_row_h - frame_pad).max(68.0);
        egui::Frame::new()
            .fill(TERM_BG)
            .stroke(Stroke::new(1.0_f32, BEVEL_DARK))
            .inner_margin(Margin::same(6))
            .show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .id_salt(("term_scroll", chip))
                    .auto_shrink([false, false])
                    .max_height(term_h)
                    .stick_to_bottom(true)
                    .show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        for line in lines.iter().rev().take(200).collect::<Vec<_>>().into_iter().rev() {
                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new(line)
                                        .color(TERM_FG)
                                        .font(FontId::monospace(11.0)),
                                )
                                .wrap(),
                            );
                        }
                    });
            });

        ui.add_space(4.0);
        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
            let prompt = match chip {
                ChipKind::Mda8086 => "MDA-8086>",
                ChipKind::Mda8051 => "8051>",
            };
            ui.label(
                egui::RichText::new(prompt)
                    .monospace()
                    .strong()
                    .color(MIDAS_NAVY),
            );
            let input_w = (ui.available_width() - 72.0).max(80.0);
            let resp = ui.add(
                egui::TextEdit::singleline(input_buf)
                    .font(FontId::monospace(11.5))
                    .desired_width(input_w),
            );
            let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            if enter || retro_button(ui, "Send", false).clicked() {
                if !input_buf.trim().is_empty() {
                    *on_submit = Some(input_buf.clone());
                    input_buf.clear();
                }
                resp.request_focus();
            }
        });
    });
}
