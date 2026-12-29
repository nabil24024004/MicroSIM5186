use eframe::egui::{self, Color32, Margin, Stroke, Vec2};
use std::collections::HashMap;
use std::sync::Arc;

use crate::manuals::homework::{verify_homework, HomeworkId, HomeworkResult};
use crate::manuals::{Experiment, PdfDocumentEntry};
use crate::pdf::PdfEngine;
use crate::sim::ChipKind;
use crate::ui::theme::*;

pub enum GuideAction {
    None,
    SelectExperiment(usize),
    LoadTemplateAndWire(usize),
    AutoWireOnly(usize),
    StartTutor(usize),
    OpenBundledPdfForExperiment(String),
}

pub fn draw_lab_guide_panel(
    ui: &mut egui::Ui,
    chip: ChipKind,
    experiments: &[Experiment],
    active_exp_idx: usize,
) -> GuideAction {
    let mut action = GuideAction::None;

    retro_panel_box(
        ui,
        &format!("{} Lab Experiments", chip.short_name()),
        |ui| {
            // Chipwise experiment selector — wraps cleanly across widths with no cramped scrollbar
            ui.horizontal_wrapped(|ui| {
                for (idx, exp) in experiments.iter().enumerate() {
                    if exp.chip != chip {
                        continue;
                    }
                    let badge = if exp.is_official_pdf { "PDF" } else { "KIT" };
                    let label = format!("[{}] {}", badge, exp.number);
                    if retro_button(ui, &label, idx == active_exp_idx).clicked() {
                        action = GuideAction::SelectExperiment(idx);
                    }
                }
            });

            ui.add_space(6.0);
            if let Some(exp) = experiments.get(active_exp_idx) {
                // Action buttons row
                ui.horizontal_wrapped(|ui| {
                    if retro_button(ui, "Load Template Code & Wire", true).clicked() {
                        action = GuideAction::LoadTemplateAndWire(active_exp_idx);
                    }
                    if retro_button(ui, "Auto-Wire Kit", false).clicked() {
                        action = GuideAction::AutoWireOnly(active_exp_idx);
                    }
                    if exp.tutor_steps.is_some()
                        && retro_button(ui, "Start Guided Keypad Tutor", false).clicked()
                    {
                        action = GuideAction::StartTutor(active_exp_idx);
                    }
                    if exp.is_official_pdf
                        && retro_button(ui, "View Official PDF", false).clicked()
                    {
                        action = GuideAction::OpenBundledPdfForExperiment(format!("bundled_{}", exp.id));
                    }
                });

                ui.add_space(6.0);
                // Dedicated full-height vertical scroll inside the standalone Lab Docs OS window.
                egui::Frame::new()
                    .fill(CODE_BG)
                    .stroke(Stroke::new(1.0_f32, BEVEL_DARK))
                    .inner_margin(Margin::same(10))
                    .show(ui, |ui| {
                        let scroll_h = (ui.available_height() - 4.0).max(160.0);
                        let out = egui::ScrollArea::vertical()
                            .id_salt(("guide_scroll", exp.id))
                            .auto_shrink([false, false])
                            .max_height(scroll_h)
                            .show(ui, |ui| {
                                let content_w = (ui.available_width() - 16.0).max(260.0);
                                ui.set_min_width(content_w);
                                ui.set_max_width(content_w);

                                ui.add(
                                    egui::Label::new(
                                        egui::RichText::new(format!("{}: {}", exp.number, exp.title))
                                            .strong()
                                            .color(MIDAS_NAVY)
                                            .size(13.0),
                                    )
                                    .wrap(),
                                );
                                ui.add_space(6.0);

                                section_heading(ui, "Objectives");
                                for (i, o) in exp.objectives.iter().enumerate() {
                                    ui.add(
                                        egui::Label::new(
                                            egui::RichText::new(format!(
                                                "{}) {}",
                                                (b'a' + i as u8) as char,
                                                o
                                            ))
                                            .size(11.5),
                                        )
                                        .wrap(),
                                    );
                                }

                                ui.add_space(8.0);
                                section_heading(ui, "Theory & Hardware Notes");
                                for t in &exp.theory_sections {
                                    ui.add(egui::Label::new(egui::RichText::new(*t).size(11.5)).wrap());
                                    ui.add_space(3.0);
                                }

                                if !exp.wiring_guide.is_empty() {
                                    ui.add_space(8.0);
                                    section_heading(ui, "Kit Wiring & I/O Map");
                                    let key_w = (content_w * 0.28).clamp(130.0, 240.0);
                                    let val_w = (content_w - key_w - 20.0).max(160.0);
                                    egui::Grid::new(("wiring_tbl", exp.id))
                                        .num_columns(2)
                                        .striped(true)
                                        .spacing([12.0, 4.0])
                                        .show(ui, |ui| {
                                            for (k, v) in &exp.wiring_guide {
                                                ui.add_sized(
                                                    [key_w, 0.0],
                                                    egui::Label::new(
                                                        egui::RichText::new(k)
                                                            .monospace()
                                                            .strong()
                                                            .size(11.0),
                                                    )
                                                    .wrap(),
                                                );
                                                ui.add_sized(
                                                    [val_w, 0.0],
                                                    egui::Label::new(
                                                        egui::RichText::new(v).size(11.0),
                                                    )
                                                    .wrap(),
                                                );
                                                ui.end_row();
                                            }
                                        });
                                }

                                if !exp.procedure_steps.is_empty() {
                                    ui.add_space(8.0);
                                    section_heading(ui, "Step-by-Step Procedure");
                                    for (i, s) in exp.procedure_steps.iter().enumerate() {
                                        ui.add(
                                            egui::Label::new(
                                                egui::RichText::new(format!("{}. {}", i + 1, s))
                                                    .size(11.5),
                                            )
                                            .wrap(),
                                        );
                                        ui.add_space(2.0);
                                    }
                                }

                                if !exp.homework_prompts.is_empty() {
                                    ui.add_space(8.0);
                                    section_heading(ui, "Homework Assignment");
                                    for hw in &exp.homework_prompts {
                                        ui.add(
                                            egui::Label::new(
                                                egui::RichText::new(format!("• {}", hw)).size(11.5),
                                            )
                                            .wrap(),
                                        );
                                        ui.add_space(2.0);
                                    }
                                }
                                ui.add_space(8.0);
                            });
                        ui.ctx().data_mut(|d| {
                            d.insert_temp(egui::Id::new("micosim_last_guide_scroll_id"), out.id);
                        });
                    });
            }
        },
    );

    action
}

fn section_heading(ui: &mut egui::Ui, text: &str) {
    ui.label(
        egui::RichText::new(text)
            .strong()
            .color(MIDAS_NAVY)
            .size(11.5),
    );
    ui.separator();
}

pub struct PdfViewerState {
    pub selected_doc_idx: usize,
    pub page_idx: u32,
    pub zoom_pct: u32,
    pub textures: HashMap<(String, u32, u32), egui::TextureHandle>,
}

impl Default for PdfViewerState {
    fn default() -> Self {
        Self {
            selected_doc_idx: 0,
            page_idx: 0,
            zoom_pct: 100,
            textures: HashMap::new(),
        }
    }
}

pub enum PdfPanelAction {
    None,
    ImportPdf,
    RefreshManualsFolder,
}

pub fn draw_pdf_viewer_panel(
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    docs: &[PdfDocumentEntry],
    state: &mut PdfViewerState,
    engine: &mut PdfEngine,
) -> PdfPanelAction {
    let mut action = PdfPanelAction::None;

    if let Some(rendered) = engine.poll() {
        let key = (
            rendered.doc_id.clone(),
            rendered.page_index,
            rendered.zoom_pct,
        );
        let img = egui::ColorImage::from_rgba_unmultiplied(
            [rendered.width as usize, rendered.height as usize],
            &rendered.rgba,
        );
        let tex = ctx.load_texture(
            format!("pdf_{}_{}_{}", key.0, key.1, key.2),
            img,
            egui::TextureOptions::LINEAR,
        );
        state.textures.insert(key, tex);
    }

    retro_panel_box(ui, "Native In-App PDF Lab Manual Viewer", |ui| {
        ui.horizontal_wrapped(|ui| {
            let cur_title = docs
                .get(state.selected_doc_idx)
                .map(|d| d.title.as_str())
                .unwrap_or("No PDF");
            let combo_w = (ui.available_width() - 230.0).clamp(180.0, 520.0);
            egui::ComboBox::from_id_salt("pdf_doc_combo")
                .selected_text(cur_title)
                .width(combo_w)
                .show_ui(ui, |ui| {
                    for (idx, doc) in docs.iter().enumerate() {
                        if ui
                            .selectable_value(&mut state.selected_doc_idx, idx, &doc.title)
                            .clicked()
                        {
                            state.page_idx = 0;
                        }
                    }
                });

            if retro_button(ui, "Import PDF...", false).clicked() {
                action = PdfPanelAction::ImportPdf;
            }
            if retro_button(ui, "Scan manuals/", false).clicked() {
                action = PdfPanelAction::RefreshManualsFolder;
            }
        });

        ui.add_space(6.0);
        if let Some(doc) = docs.get(state.selected_doc_idx) {
            let total_pages = engine.page_count(&doc.id).unwrap_or(1);
            ui.horizontal_wrapped(|ui| {
                if retro_button(ui, "< Prev", false).clicked() && state.page_idx > 0 {
                    state.page_idx -= 1;
                }
                ui.label(
                    egui::RichText::new(format!("Page {} / {}", state.page_idx + 1, total_pages))
                        .monospace()
                        .strong()
                        .size(11.0),
                );
                if retro_button(ui, "Next >", false).clicked()
                    && state.page_idx + 1 < total_pages
                {
                    state.page_idx += 1;
                }

                ui.separator();
                for z in [75u32, 100, 125, 150] {
                    if retro_button(ui, &format!("{}%", z), state.zoom_pct == z).clicked() {
                        state.zoom_pct = z;
                    }
                }
            });

            ui.add_space(6.0);
            let key = (doc.id.clone(), state.page_idx, state.zoom_pct);
            if !state.textures.contains_key(&key) {
                let _ = engine.request_page(
                    &doc.id,
                    Arc::clone(&doc.bytes),
                    state.page_idx,
                    state.zoom_pct,
                );
                ctx.request_repaint();
            }

            if let Some(err) = &engine.last_error {
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(format!("PDF Render Error: {}", err))
                            .color(DIFF_FLASH),
                    )
                    .wrap(),
                );
            }

            // Full-height 2D ScrollArea inside the standalone Lab Docs OS window so tall and
            // zoomed PDF pages scroll smoothly both vertically and horizontally.
            egui::Frame::new()
                .fill(Color32::from_rgb(0x52, 0x56, 0x59))
                .stroke(Stroke::new(1.0_f32, BEVEL_DARK))
                .inner_margin(Margin::same(10))
                .show(ui, |ui| {
                    let scroll_h = (ui.available_height() - 4.0).max(180.0);
                    let avail_w = (ui.available_width() - 16.0).max(240.0);
                    let out = egui::ScrollArea::both()
                        .id_salt("pdf_page_scroll")
                        .auto_shrink([false, false])
                        .max_height(scroll_h)
                        .show(ui, |ui| {
                            if let Some(tex) = state.textures.get(&key) {
                                let sz = tex.size_vec2();
                                let display_w = (sz.x * 0.85).max(240.0);
                                let display_h = display_w * (sz.y / sz.x.max(1.0));
                                let pad_x = ((avail_w - display_w) * 0.5).max(0.0);
                                ui.horizontal(|ui| {
                                    if pad_x > 0.0 {
                                        ui.add_space(pad_x);
                                    }
                                    ui.image(egui::load::SizedTexture::new(
                                        tex.id(),
                                        Vec2::new(display_w, display_h),
                                    ));
                                });
                            } else {
                                ui.allocate_ui_with_layout(
                                    Vec2::new(avail_w, scroll_h.max(260.0)),
                                    egui::Layout::top_down(egui::Align::Center),
                                    |ui| {
                                        ui.add_space((scroll_h * 0.35).max(40.0));
                                        ui.spinner();
                                        ui.add_space(8.0);
                                        ui.colored_label(
                                            Color32::WHITE,
                                            "Rendering PDF page via Windows.Data.Pdf...",
                                        );
                                    },
                                );
                            }
                        });
                    ui.ctx().data_mut(|d| {
                        d.insert_temp(egui::Id::new("micosim_last_pdf_scroll_id"), out.id);
                    });
                });
        } else {
            ui.add(
                egui::Label::new(
                    "No PDF loaded. Click 'Import PDF...' or place .pdf files inside manuals/.",
                )
                .wrap(),
            );
        }
    });

    action
}

pub fn draw_homework_panel(
    ui: &mut egui::Ui,
    chip: ChipKind,
    current_source: &str,
    results: &mut HashMap<HomeworkId, HomeworkResult>,
) {
    let tasks = match chip {
        ChipKind::Mda8086 => vec![
            HomeworkId::Mda8086Exp02Hw1,
            HomeworkId::Mda8086Exp02Hw2,
            HomeworkId::Mda8086Exp03Hw1,
        ],
        ChipKind::Mda8051 => vec![HomeworkId::Mda8051Exp03Hw1],
    };

    retro_panel_box(
        ui,
        &format!("{} Homework Auto-Verifier", chip.short_name()),
        |ui| {
            ui.add(
                egui::Label::new(
                    egui::RichText::new(
                        "Write your solution in the Code Editor in the main window, then click 'Verify Current Code' to test it automatically against the lab manual requirements.",
                    )
                    .size(11.5),
                )
                .wrap(),
            );
            ui.add_space(8.0);

            let scroll_h = (ui.available_height() - 4.0).max(160.0);
            egui::ScrollArea::vertical()
                .id_salt("hw_scroll")
                .auto_shrink([false, false])
                .max_height(scroll_h)
                .show(ui, |ui| {
                    let content_w = (ui.available_width() - 16.0).max(260.0);
                    ui.set_min_width(content_w);
                    ui.set_max_width(content_w);

                    for hw_id in tasks {
                        egui::Frame::new()
                            .fill(BG_WIN98)
                            .stroke(Stroke::new(1.0_f32, BEVEL_DARK))
                            .inner_margin(Margin::same(8))
                            .show(ui, |ui| {
                                ui.set_min_width((content_w - 18.0).max(220.0));
                                ui.add(
                                    egui::Label::new(
                                        egui::RichText::new(hw_id.title())
                                            .strong()
                                            .color(MIDAS_NAVY)
                                            .size(12.0),
                                    )
                                    .wrap(),
                                );
                                ui.add_space(4.0);
                                if retro_button(ui, "Verify Current Code", true).clicked() {
                                    let res = verify_homework(hw_id, current_source);
                                    results.insert(hw_id, res);
                                }
                                if let Some(res) = results.get(&hw_id) {
                                    ui.add_space(6.0);
                                    let col = if res.passed {
                                        Color32::from_rgb(0x0D, 0x6E, 0x25)
                                    } else {
                                        Color32::from_rgb(0xB0, 0x00, 0x00)
                                    };
                                    ui.add(
                                        egui::Label::new(
                                            egui::RichText::new(&res.summary)
                                                .color(col)
                                                .strong()
                                                .size(11.5),
                                        )
                                        .wrap(),
                                    );
                                }
                            });
                        ui.add_space(8.0);
                    }
                });
        },
    );
}
