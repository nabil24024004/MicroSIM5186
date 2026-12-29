use eframe::egui::{self, Color32, FontId, Margin, Rect, Sense, Stroke, TextFormat, Vec2};

use crate::manuals::Experiment;
use crate::sim::{BreakpointSet, ChipKind, Diagnostic};
use crate::ui::theme::*;

pub enum EditorAction {
    None,
    LoadExperiment(usize),
    CopyCode,
}

pub fn draw_code_editor(
    ui: &mut egui::Ui,
    chip: ChipKind,
    code: &mut String,
    breakpoints: &mut BreakpointSet,
    active_line: Option<usize>,
    diagnostics: &[Diagnostic],
    experiments: &[Experiment],
    active_exp_idx: usize,
    copied_recently: bool,
) -> EditorAction {
    let font = FontId::monospace(12.5);
    let row_h = ui.fonts(|f| f.row_height(&font));
    let line_count = code.split('\n').count().max(1);
    let mut action = EditorAction::None;

    let title = match chip {
        ChipKind::Mda8086 => "WinIDE-8086 Source Editor (.ASM)",
        ChipKind::Mda8051 => "WinEMS51 Source Editor (.ASM)",
    };

    retro_panel_box(ui, title, |ui| {
        let selected_lbl = match experiments.get(active_exp_idx) {
            Some(exp) if exp.chip == chip => format!("{} — {}", exp.number, exp.title),
            _ => "Select Lab Report Code...".to_string(),
        };

        let combo_w = (ui.available_width() - 195.0).clamp(90.0, 320.0);
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new("Load Code:")
                    .strong()
                    .size(11.0)
                    .color(MIDAS_NAVY),
            );
            egui::ComboBox::from_id_salt(("editor_load_code", chip))
                .width(combo_w)
                .selected_text(selected_lbl)
                .show_ui(ui, |ui| {
                    ui.label(
                        egui::RichText::new("Attached Lab Reports (PDF)")
                            .strong()
                            .color(MIDAS_NAVY)
                            .size(11.0),
                    );
                    for (idx, exp) in experiments.iter().enumerate() {
                        if exp.chip == chip && exp.is_official_pdf {
                            let item_lbl = format!("{} — {}", exp.number, exp.title);
                            if ui.selectable_label(idx == active_exp_idx, item_lbl).clicked() {
                                action = EditorAction::LoadExperiment(idx);
                            }
                        }
                    }

                    ui.separator();
                    ui.label(
                        egui::RichText::new("Bonus Kit Templates")
                            .strong()
                            .color(TEXT_MUTED)
                            .size(10.5),
                    );
                    for (idx, exp) in experiments.iter().enumerate() {
                        if exp.chip == chip && !exp.is_official_pdf {
                            let item_lbl = format!("{} — {}", exp.number, exp.title);
                            if ui.selectable_label(idx == active_exp_idx, item_lbl).clicked() {
                                action = EditorAction::LoadExperiment(idx);
                            }
                        }
                    }
                });

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let copy_lbl = if copied_recently { "Copied!" } else { "Copy" };
                if retro_icon_button(ui, RetroIcon::Copy, copy_lbl, copied_recently)
                    .on_hover_text("Copy code to clipboard")
                    .clicked()
                {
                    action = EditorAction::CopyCode;
                }
            });
        });

        ui.add_space(4.0);
        let diag_reserve = if diagnostics.is_empty() { 0.0 } else { 88.0 };
        let frame_margin = 6.0_f32;
        let scroll_h = (ui.available_height() - diag_reserve - frame_margin).max(110.0);

        egui::Frame::new()
            .fill(CODE_BG)
            .stroke(Stroke::new(1.0_f32, BEVEL_DARK))
            .inner_margin(Margin::same(2))
            .show(ui, |ui| {
                egui::ScrollArea::both()
                    .id_salt(("editor_scroll", chip))
                    .auto_shrink([false, false])
                    .max_height(scroll_h)
                    .show(ui, |ui| {
                        ui.horizontal_top(|ui| {
                            // Breakpoint + line number gutter aligned with exact monospace row_h
                            let gutter_w = 46.0;
                            let min_gutter_h = (scroll_h - 20.0).max(row_h);
                            let total_h = (line_count as f32 * row_h).max(min_gutter_h);
                            let (gutter_rect, gutter_resp) = ui.allocate_exact_size(
                                Vec2::new(gutter_w, total_h),
                                Sense::click(),
                            );
                            let gp = ui.painter();
                            gp.rect_filled(gutter_rect, 0.0, Color32::from_rgb(0xEC, 0xEC, 0xE6));
                            gp.line_segment(
                                [gutter_rect.right_top(), gutter_rect.right_bottom()],
                                Stroke::new(1.0_f32, BEVEL_DARK),
                            );

                            for idx in 0..line_count {
                                let line_no = idx + 1;
                                let y = gutter_rect.top() + (idx as f32) * row_h;
                                let row_rect = Rect::from_min_size(
                                    egui::pos2(gutter_rect.left(), y),
                                    Vec2::new(gutter_w, row_h),
                                );
                                if active_line == Some(line_no) {
                                    gp.rect_filled(
                                        row_rect,
                                        0.0,
                                        Color32::from_rgb(0xFF, 0xF3, 0xA8),
                                    );
                                    let cy = row_rect.center().y;
                                    let lx = row_rect.left() + 3.0;
                                    gp.add(egui::Shape::convex_polygon(
                                        vec![
                                            egui::pos2(lx, cy - 4.0),
                                            egui::pos2(lx + 6.5, cy),
                                            egui::pos2(lx, cy + 4.0),
                                        ],
                                        Color32::from_rgb(0x00, 0x60, 0xD0),
                                        Stroke::NONE,
                                    ));
                                }
                                if breakpoints.has_line(line_no) {
                                    gp.circle_filled(
                                        egui::pos2(row_rect.left() + 8.0, row_rect.center().y),
                                        4.2,
                                        LED_RED_ON,
                                    );
                                }
                                gp.text(
                                    egui::pos2(row_rect.right() - 5.0, row_rect.center().y),
                                    egui::Align2::RIGHT_CENTER,
                                    format!("{}", line_no),
                                    FontId::monospace(11.0),
                                    TEXT_MUTED,
                                );
                            }

                            if gutter_resp.clicked() {
                                if let Some(pos) = gutter_resp.interact_pointer_pos() {
                                    let clicked_line =
                                        ((pos.y - gutter_rect.top()) / row_h).floor() as usize + 1;
                                    if clicked_line >= 1 && clicked_line <= line_count {
                                        breakpoints.toggle_line(clicked_line);
                                    }
                                }
                            }

                            // Non-wrapping syntax-highlighted code editor
                            let mut layouter =
                                |ui: &egui::Ui, string: &str, _wrap_width: f32| {
                                    let job = highlight_asm(string, &font);
                                    ui.fonts(|f| f.layout_job(job))
                                };

                            let visible_rows = ((scroll_h - 20.0) / row_h).floor().max(6.0) as usize;
                            let editor = egui::TextEdit::multiline(code)
                                .font(font.clone())
                                .code_editor()
                                .desired_width(f32::INFINITY)
                                .desired_rows(line_count.max(visible_rows))
                                .frame(false)
                                .margin(Margin::ZERO)
                                .layouter(&mut layouter);
                            ui.add(editor);
                        });
                    });
            });

        if !diagnostics.is_empty() {
            ui.add_space(4.0);
            egui::Frame::new()
                .fill(Color32::from_rgb(0xFF, 0xF8, 0xE8))
                .stroke(Stroke::new(1.0_f32, BEVEL_DARK))
                .inner_margin(Margin::same(4))
                .show(ui, |ui| {
                    egui::ScrollArea::vertical()
                        .id_salt(("diag_scroll", chip))
                        .auto_shrink([false, false])
                        .max_height(72.0)
                        .show(ui, |ui| {
                            ui.set_min_width(ui.available_width());
                            for d in diagnostics {
                                let col = if d.is_warning {
                                    Color32::from_rgb(0x9A, 0x60, 0x00)
                                } else {
                                    Color32::from_rgb(0xB8, 0x00, 0x00)
                                };
                                let tag = if d.is_warning { "WARN" } else { "ERR " };
                                ui.add(
                                    egui::Label::new(
                                        egui::RichText::new(format!(
                                            "[{}] Line {}: {}",
                                            tag, d.line, d.message
                                        ))
                                        .color(col)
                                        .monospace()
                                        .size(10.5),
                                    )
                                    .wrap(),
                                );
                            }
                        });
                });
        }
    });

    action
}

fn highlight_asm(src: &str, font: &FontId) -> egui::text::LayoutJob {
    let mut job = egui::text::LayoutJob::default();
    let comment_fmt = TextFormat {
        font_id: font.clone(),
        color: Color32::from_rgb(0x00, 0x7A, 0x00),
        ..Default::default()
    };
    let mnemonic_fmt = TextFormat {
        font_id: font.clone(),
        color: Color32::from_rgb(0x00, 0x00, 0xB8),
        ..Default::default()
    };
    let dir_fmt = TextFormat {
        font_id: font.clone(),
        color: Color32::from_rgb(0x7A, 0x00, 0x8A),
        ..Default::default()
    };
    let num_fmt = TextFormat {
        font_id: font.clone(),
        color: Color32::from_rgb(0xA6, 0x20, 0x00),
        ..Default::default()
    };
    let normal_fmt = TextFormat {
        font_id: font.clone(),
        color: TEXT_DARK,
        ..Default::default()
    };

    for (line_idx, line) in src.split('\n').enumerate() {
        if line_idx > 0 {
            job.append("\n", 0.0, normal_fmt.clone());
        }
        // Split comment outside quotes
        let mut in_sq = false;
        let mut comment_at = None;
        for (i, ch) in line.char_indices() {
            if ch == '\'' {
                in_sq = !in_sq;
            } else if ch == ';' && !in_sq {
                comment_at = Some(i);
                break;
            }
        }
        let (code_part, comment_part) = match comment_at {
            Some(i) => (&line[..i], Some(&line[i..])),
            None => (line, None),
        };

        let mut cur_start = 0usize;
        let chars: Vec<(usize, char)> = code_part.char_indices().collect();
        let mut ci = 0usize;
        while ci < chars.len() {
            let (idx, ch) = chars[ci];
            if ch == '\'' {
                if idx > cur_start {
                    job.append(&code_part[cur_start..idx], 0.0, normal_fmt.clone());
                }
                let start = idx;
                ci += 1;
                while ci < chars.len() && chars[ci].1 != '\'' {
                    ci += 1;
                }
                if ci < chars.len() {
                    ci += 1;
                }
                let end = if ci < chars.len() {
                    chars[ci].0
                } else {
                    code_part.len()
                };
                job.append(&code_part[start..end], 0.0, num_fmt.clone());
                cur_start = end;
            } else if ch.is_ascii_alphanumeric() || ch == '_' {
                if idx > cur_start {
                    job.append(&code_part[cur_start..idx], 0.0, normal_fmt.clone());
                }
                let start = idx;
                while ci < chars.len()
                    && (chars[ci].1.is_ascii_alphanumeric() || chars[ci].1 == '_')
                {
                    ci += 1;
                }
                let end = if ci < chars.len() {
                    chars[ci].0
                } else {
                    code_part.len()
                };
                let tok = &code_part[start..end];
                let up = tok.to_ascii_uppercase();
                let fmt = if matches!(
                    up.as_str(),
                    "ORG" | "EQU" | "DB" | "DW" | "END" | "SEGMENT" | "ENDS" | "ASSUME" | "PROC"
                        | "ENDP" | "OFFSET"
                ) {
                    dir_fmt.clone()
                } else if tok.as_bytes()[0].is_ascii_digit() {
                    num_fmt.clone()
                } else if matches!(
                    up.as_str(),
                    "MOV" | "MOVC" | "MOVX" | "ADD" | "ADDC" | "SUB" | "SUBB" | "INC" | "DEC"
                        | "MUL" | "DIV" | "ANL" | "ORL" | "XRL" | "AND" | "OR" | "XOR" | "NOT"
                        | "JMP" | "LJMP" | "SJMP" | "AJMP" | "CALL" | "LCALL" | "ACALL" | "RET"
                        | "RETI" | "JZ" | "JNZ" | "JC" | "JNC" | "JE" | "JNE" | "LOOP" | "CJNE"
                        | "DJNZ" | "SETB" | "CLR" | "CPL" | "SWAP" | "PUSH" | "POP" | "IN" | "OUT"
                        | "HLT" | "NOP" | "ROL" | "ROR" | "SHL" | "SHR" | "LEA" | "INT"
                ) {
                    mnemonic_fmt.clone()
                } else {
                    normal_fmt.clone()
                };
                job.append(tok, 0.0, fmt);
                cur_start = end;
            } else {
                ci += 1;
            }
        }
        if cur_start < code_part.len() {
            job.append(&code_part[cur_start..], 0.0, normal_fmt.clone());
        }
        if let Some(c) = comment_part {
            job.append(c, 0.0, comment_fmt.clone());
        }
    }
    job
}
