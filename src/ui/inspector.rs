use eframe::egui::{self, Color32, Margin, Stroke};

use crate::sim::cpu8051::kit::Mda8051Kit;
use crate::sim::cpu8051::{
    SFR_IE, SFR_P0, SFR_P1, SFR_P2, SFR_P3, SFR_TCON, SFR_TH0, SFR_TH1, SFR_TL0, SFR_TL1, SFR_TMOD,
};
use crate::sim::cpu8086::kit::Mda8086Kit;
use crate::sim::cpu8086::{FL_AF, FL_CF, FL_DF, FL_IF, FL_OF, FL_PF, FL_SF, FL_ZF};
use crate::sim::ppi8255::Ppi8255;
use crate::ui::theme::*;

#[derive(Debug, Clone, Default)]
pub struct PrevRegs8051 {
    pub a: u8,
    pub b: u8,
    pub psw: u8,
    pub sp: u8,
    pub dptr: u16,
    pub pc: u16,
    pub p1: u8,
    pub r: [u8; 8],
}

#[derive(Debug, Clone, Default)]
pub struct PrevRegs8086 {
    pub ax: u16,
    pub bx: u16,
    pub cx: u16,
    pub dx: u16,
    pub si: u16,
    pub di: u16,
    pub bp: u16,
    pub sp: u16,
    pub cs: u16,
    pub ds: u16,
    pub es: u16,
    pub ss: u16,
    pub ip: u16,
    pub flags: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemRegion8051 {
    InternalRam,
    SfrSpace,
    ExternalRam,
}

pub fn draw_registers_8051(ui: &mut egui::Ui, kit: &Mda8051Kit, prev: &PrevRegs8051) {
    let cpu = &kit.cpu;
    let a = cpu.acc();
    let b = cpu.b_reg();
    let psw = cpu.psw();
    let sp = cpu.sp();
    let dptr = cpu.dptr();
    let p1 = cpu.read_sfr(SFR_P1);

    let draw_core = |ui: &mut egui::Ui| {
        ui.label(egui::RichText::new("Core Registers").strong().color(MIDAS_NAVY).size(11.5));
        ui.add_space(3.0);
        egui::Grid::new("reg8051_grid")
            .num_columns(3)
            .striped(true)
            .spacing([14.0, 4.0])
            .show(ui, |ui| {
                reg8_row(ui, "A (ACC)", a, prev.a);
                reg8_row(ui, "B", b, prev.b);
                reg16_row(ui, "PC", cpu.pc, prev.pc);
                reg16_row(ui, "DPTR", dptr, prev.dptr);
                reg8_row(ui, "SP", sp, prev.sp);
                reg8_row(ui, "PSW", psw, prev.psw);
                reg8_row(ui, "P1 (Port 1)", p1, prev.p1);
            });

        ui.add_space(8.0);
        ui.label(egui::RichText::new("PSW Flags:").strong().color(MIDAS_NAVY).size(11.5));
        ui.add_space(3.0);
        ui.horizontal_wrapped(|ui| {
            for (bit, name) in [(7, "CY"), (6, "AC"), (5, "F0"), (4, "RS1"), (3, "RS0"), (2, "OV"), (0, "P")] {
                let on = ((psw >> bit) & 1) != 0;
                flag_badge(ui, name, on);
            }
        });
    };

    let draw_sfrs = |ui: &mut egui::Ui| {
        let bank = (psw >> 3) & 0x03;
        ui.label(
            egui::RichText::new(format!("Active Register Bank {} (R0-R7):", bank))
                .strong()
                .color(MIDAS_NAVY)
                .size(11.5),
        );
        ui.add_space(3.0);
        egui::Grid::new("rn8051_grid")
            .num_columns(4)
            .striped(true)
            .spacing([12.0, 4.0])
            .show(ui, |ui| {
                for i in 0..8u8 {
                    let v = cpu.read_rn(i);
                    let changed = v != prev.r[i as usize];
                    let col = if changed { DIFF_FLASH } else { TEXT_DARK };
                    ui.colored_label(
                        col,
                        egui::RichText::new(format!("R{}={:02X}H", i, v))
                            .monospace()
                            .size(11.0),
                    );
                    if i == 3 {
                        ui.end_row();
                    }
                }
            });

        ui.add_space(8.0);
        ui.label(
            egui::RichText::new("Ports, Timers & Interrupt SFRs:")
                .strong()
                .color(MIDAS_NAVY)
                .size(11.5),
        );
        ui.add_space(3.0);
        egui::Grid::new("sfr8051_grid")
            .num_columns(2)
            .striped(true)
            .spacing([14.0, 4.0])
            .show(ui, |ui| {
                for (name, addr) in [
                    ("P0 / P2 / P3", None),
                    ("TMOD", Some(SFR_TMOD)),
                    ("TCON", Some(SFR_TCON)),
                    ("TH0 / TL0", None),
                    ("TH1 / TL1", None),
                    ("IE (EA/ET1/ET0)", Some(SFR_IE)),
                ] {
                    ui.label(egui::RichText::new(name).monospace().size(11.0));
                    match name {
                        "P0 / P2 / P3" => {
                            ui.label(
                                egui::RichText::new(format!(
                                    "{:02X} / {:02X} / {:02X}",
                                    cpu.read_sfr(SFR_P0),
                                    cpu.read_sfr(SFR_P2),
                                    cpu.read_sfr(SFR_P3)
                                ))
                                .monospace()
                                .size(11.0),
                            );
                        }
                        "TH0 / TL0" => {
                            ui.label(
                                egui::RichText::new(format!(
                                    "{:02X} / {:02X}",
                                    cpu.read_sfr(SFR_TH0),
                                    cpu.read_sfr(SFR_TL0)
                                ))
                                .monospace()
                                .size(11.0),
                            );
                        }
                        "TH1 / TL1" => {
                            ui.label(
                                egui::RichText::new(format!(
                                    "{:02X} / {:02X}",
                                    cpu.read_sfr(SFR_TH1),
                                    cpu.read_sfr(SFR_TL1)
                                ))
                                .monospace()
                                .size(11.0),
                            );
                        }
                        _ => {
                            let v = cpu.read_sfr(addr.unwrap());
                            ui.label(
                                egui::RichText::new(format!("{:02X}H ({:08b}B)", v, v))
                                    .monospace()
                                    .size(11.0),
                            );
                        }
                    }
                    ui.end_row();
                }
            });

        ui.add_space(8.0);
        ui.label(
            egui::RichText::new("Exp 03 Control Buffers (IRAM 40H-43H):")
                .strong()
                .color(MIDAS_NAVY)
                .size(11.5),
        );
        ui.add(
            egui::Label::new(
                egui::RichText::new(format!(
                    "SPD_BUF(40H)={}  SET_BUF(41H)={}  DA_BUF(42H)={:02X}H  TIME_BUF(43H)={}",
                    cpu.iram[0x40], cpu.iram[0x41], cpu.iram[0x42], cpu.iram[0x43]
                ))
                .monospace()
                .size(11.0),
            )
            .wrap(),
        );
    };

    retro_panel_box(ui, "8051 Registers, PSW Flags & Timers", |ui| {
        if ui.available_width() >= 760.0 {
            ui.columns(2, |cols| {
                draw_core(&mut cols[0]);
                draw_sfrs(&mut cols[1]);
            });
        } else {
            draw_core(ui);
            ui.add_space(8.0);
            ui.separator();
            ui.add_space(4.0);
            draw_sfrs(ui);
        }
    });
}

pub fn draw_registers_8086(ui: &mut egui::Ui, kit: &Mda8086Kit, prev: &PrevRegs8086) {
    let cpu = &kit.cpu;

    let draw_general = |ui: &mut egui::Ui| {
        ui.label(
            egui::RichText::new("General, Index & Pointer Registers")
                .strong()
                .color(MIDAS_NAVY)
                .size(11.5),
        );
        ui.add_space(3.0);
        egui::Grid::new("reg8086_gen_grid")
            .num_columns(3)
            .striped(true)
            .spacing([14.0, 4.0])
            .show(ui, |ui| {
                reg16_row(ui, "AX", cpu.ax, prev.ax);
                reg16_row(ui, "BX", cpu.bx, prev.bx);
                reg16_row(ui, "CX", cpu.cx, prev.cx);
                reg16_row(ui, "DX", cpu.dx, prev.dx);
                reg16_row(ui, "SI", cpu.si, prev.si);
                reg16_row(ui, "DI", cpu.di, prev.di);
                reg16_row(ui, "BP", cpu.bp, prev.bp);
                reg16_row(ui, "SP", cpu.sp, prev.sp);
            });
    };

    let draw_seg_flags = |ui: &mut egui::Ui| {
        ui.label(
            egui::RichText::new("Segment, Instruction Pointer & FLAGS")
                .strong()
                .color(MIDAS_NAVY)
                .size(11.5),
        );
        ui.add_space(3.0);
        egui::Grid::new("reg8086_seg_grid")
            .num_columns(3)
            .striped(true)
            .spacing([14.0, 4.0])
            .show(ui, |ui| {
                reg16_row(ui, "CS", cpu.cs, prev.cs);
                reg16_row(ui, "DS", cpu.ds, prev.ds);
                reg16_row(ui, "ES", cpu.es, prev.es);
                reg16_row(ui, "SS", cpu.ss, prev.ss);
                reg16_row(ui, "IP", cpu.ip, prev.ip);
                reg16_row(ui, "FLAGS", cpu.flags, prev.flags);
            });

        ui.add_space(8.0);
        ui.label(egui::RichText::new("Processor Flags:").strong().color(MIDAS_NAVY).size(11.5));
        ui.add_space(3.0);
        ui.horizontal_wrapped(|ui| {
            for (mask, name) in [
                (FL_OF, "OF"),
                (FL_DF, "DF"),
                (FL_IF, "IF"),
                (FL_SF, "SF"),
                (FL_ZF, "ZF"),
                (FL_AF, "AF"),
                (FL_PF, "PF"),
                (FL_CF, "CF"),
            ] {
                flag_badge(ui, name, (cpu.flags & mask) != 0);
            }
        });
    };

    retro_panel_box(ui, "8086 16-bit Registers & FLAGS", |ui| {
        if ui.available_width() >= 700.0 {
            ui.columns(2, |cols| {
                draw_general(&mut cols[0]);
                draw_seg_flags(&mut cols[1]);
            });
        } else {
            draw_general(ui);
            ui.add_space(8.0);
            ui.separator();
            ui.add_space(4.0);
            draw_seg_flags(ui);
        }
    });
}

fn reg8_row(ui: &mut egui::Ui, name: &str, val: u8, prev: u8) {
    let changed = val != prev;
    let col = if changed { DIFF_FLASH } else { TEXT_DARK };
    ui.label(egui::RichText::new(name).monospace().strong().size(11.0));
    ui.colored_label(col, egui::RichText::new(format!("{:02X}H", val)).monospace().size(11.0));
    ui.label(egui::RichText::new(format!("{} ({:08b})", val, val)).monospace().color(TEXT_MUTED).size(10.5));
    ui.end_row();
}

fn reg16_row(ui: &mut egui::Ui, name: &str, val: u16, prev: u16) {
    let changed = val != prev;
    let col = if changed { DIFF_FLASH } else { TEXT_DARK };
    ui.label(egui::RichText::new(name).monospace().strong().size(11.0));
    ui.colored_label(col, egui::RichText::new(format!("{:04X}H", val)).monospace().size(11.0));
    ui.label(egui::RichText::new(format!("{}", val)).monospace().color(TEXT_MUTED).size(10.5));
    ui.end_row();
}

fn flag_badge(ui: &mut egui::Ui, name: &str, on: bool) {
    let bg = if on { MIDAS_NAVY } else { Color32::from_rgb(0xC8, 0xC4, 0xBC) };
    let fg = if on { Color32::WHITE } else { TEXT_MUTED };
    egui::Frame::new()
        .fill(bg)
        .stroke(Stroke::new(1.0_f32, BEVEL_DARK))
        .inner_margin(Margin::symmetric(6, 2))
        .show(ui, |ui| {
            ui.label(egui::RichText::new(format!("{}={}", name, if on { 1 } else { 0 })).color(fg).monospace().size(10.5));
        });
}

pub fn draw_memory_8051(
    ui: &mut egui::Ui,
    kit: &Mda8051Kit,
    region: &mut MemRegion8051,
    addr_input: &mut String,
    base_addr: &mut u16,
) {
    retro_panel_box(ui, "8051 Memory & SFR Hex Viewer", |ui| {
        ui.horizontal_wrapped(|ui| {
            for (r, lbl) in [
                (MemRegion8051::InternalRam, "IRAM (00-FF)"),
                (MemRegion8051::SfrSpace, "SFR (80-FF)"),
                (MemRegion8051::ExternalRam, "XRAM (0000-FFFF)"),
            ] {
                if retro_button(ui, lbl, *region == r).clicked() {
                    *region = r;
                }
            }
        });
        if *region == MemRegion8051::ExternalRam {
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.label("Goto Hex:");
                let resp = ui.add(egui::TextEdit::singleline(addr_input).desired_width(68.0));
                let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                if enter || retro_button(ui, "Jump", false).clicked() {
                    if let Ok(a) = u16::from_str_radix(addr_input.trim().trim_end_matches(['H', 'h']), 16) {
                        *base_addr = a & 0xFFF0;
                    }
                }
                if retro_button(ui, "0000H", false).clicked() {
                    *base_addr = 0x0000;
                }
                if retro_button(ui, "2000H", false).clicked() {
                    *base_addr = 0x2000;
                }
            });
        }
        ui.add_space(6.0);
        egui::Frame::new()
            .fill(CODE_BG)
            .stroke(Stroke::new(1.0_f32, BEVEL_DARK))
            .inner_margin(Margin::same(8))
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                // Render all 8-16 hex rows at full natural height (horizontal scroll only if narrow)
                egui::ScrollArea::horizontal()
                    .id_salt("mem8051_hscroll")
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        render_hex_header(ui);
                        let (start, count) = match region {
                            MemRegion8051::InternalRam => (0u16, 256usize),
                            MemRegion8051::SfrSpace => (0x80u16, 128usize),
                            MemRegion8051::ExternalRam => (*base_addr, 256usize),
                        };
                        for row in 0..(count / 16) {
                            let row_addr = start.wrapping_add((row * 16) as u16);
                            let mut bytes = [0u8; 16];
                            for c in 0..16 {
                                let a = row_addr.wrapping_add(c as u16);
                                bytes[c] = match region {
                                    MemRegion8051::InternalRam => kit.cpu.iram[a as usize],
                                    MemRegion8051::SfrSpace => kit.cpu.read_sfr(a as u8),
                                    MemRegion8051::ExternalRam => kit.cpu.xram[a as usize],
                                };
                            }
                            render_hex_row(ui, row_addr, &bytes);
                        }
                    });
            });
    });
}

pub fn draw_memory_8086(
    ui: &mut egui::Ui,
    kit: &Mda8086Kit,
    addr_input: &mut String,
    base_addr: &mut u16,
) {
    retro_panel_box(ui, "8086 Memory Hex Viewer (CS Segment)", |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.label("Goto Hex:");
            let resp = ui.add(egui::TextEdit::singleline(addr_input).desired_width(68.0));
            let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            if enter || retro_button(ui, "Jump", false).clicked() {
                if let Ok(a) = u16::from_str_radix(addr_input.trim().trim_end_matches(['H', 'h']), 16) {
                    *base_addr = a & 0xFFF0;
                }
            }
            if retro_button(ui, "1000H", false).clicked() {
                *base_addr = 0x1000;
            }
            if retro_button(ui, "0200H", false).clicked() {
                *base_addr = 0x0200;
            }
        });
        ui.add_space(6.0);
        egui::Frame::new()
            .fill(CODE_BG)
            .stroke(Stroke::new(1.0_f32, BEVEL_DARK))
            .inner_margin(Margin::same(8))
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                egui::ScrollArea::horizontal()
                    .id_salt("mem8086_hscroll")
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        render_hex_header(ui);
                        for row in 0..16u16 {
                            let row_addr = base_addr.wrapping_add(row * 16);
                            let mut bytes = [0u8; 16];
                            for c in 0..16u16 {
                                bytes[c as usize] = kit.cpu.read8(kit.cpu.cs, row_addr.wrapping_add(c));
                            }
                            render_hex_row(ui, row_addr, &bytes);
                        }
                    });
            });
    });
}

fn render_hex_header(ui: &mut egui::Ui) {
    ui.label(
        egui::RichText::new(
            "ADDR  00 01 02 03 04 05 06 07  08 09 0A 0B 0C 0D 0E 0F  ASCII",
        )
        .monospace()
        .strong()
        .color(MIDAS_NAVY)
        .size(11.0),
    );
    ui.separator();
}

fn render_hex_row(ui: &mut egui::Ui, addr: u16, bytes: &[u8; 16]) {
    let mut s = format!("{:04X}: ", addr);
    for (i, &b) in bytes.iter().enumerate() {
        if i == 8 {
            s.push(' ');
        }
        s.push_str(&format!("{:02X} ", b));
    }
    s.push(' ');
    for &b in bytes {
        let ch = if (0x20..=0x7E).contains(&b) {
            b as char
        } else {
            '.'
        };
        s.push(ch);
    }
    ui.label(egui::RichText::new(s).monospace().size(11.0));
}

pub fn draw_ppi_inspector(ui: &mut egui::Ui, ppis: &[&Ppi8255]) {
    let draw_card = |ui: &mut egui::Ui, ppi: &Ppi8255| {
        let st = ppi.decoded_status();
        egui::Frame::new()
            .fill(BG_WIN98)
            .stroke(Stroke::new(1.0_f32, BEVEL_DARK))
            .inner_margin(Margin::same(8))
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.label(
                    egui::RichText::new(st.name)
                        .strong()
                        .color(MIDAS_NAVY)
                        .size(12.0),
                );
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(format!(
                            "Control Word: {:02X}H ({:08b}B)  |  Grp A Mode {}  |  Grp B Mode {}",
                            st.control_word, st.control_word, st.group_a_mode, st.group_b_mode
                        ))
                        .monospace()
                        .size(10.5),
                    )
                    .wrap(),
                );
                ui.add_space(4.0);
                ppi_port_row(ui, "Port A", st.port_a, if st.pa_is_input { "IN" } else { "OUT" });
                ppi_port_row(ui, "Port B", st.port_b, if st.pb_is_input { "IN" } else { "OUT" });
                ppi_port_row(
                    ui,
                    "Port C",
                    st.port_c,
                    &format!(
                        "{}/{}",
                        if st.pcu_is_input { "IN" } else { "OUT" },
                        if st.pcl_is_input { "IN" } else { "OUT" }
                    ),
                );
            });
    };

    retro_panel_box(ui, "8255A PPI Live Control Word & Port Pin Inspector", |ui| {
        if ppis.len() == 2 && ui.available_width() >= 760.0 {
            ui.columns(2, |cols| {
                draw_card(&mut cols[0], ppis[0]);
                draw_card(&mut cols[1], ppis[1]);
            });
        } else {
            for (idx, ppi) in ppis.iter().enumerate() {
                if idx > 0 {
                    ui.add_space(8.0);
                }
                draw_card(ui, ppi);
            }
        }
    });
}

fn ppi_port_row(ui: &mut egui::Ui, name: &str, val: u8, dir: &str) {
    ui.horizontal_wrapped(|ui| {
        ui.label(
            egui::RichText::new(format!("{} [{:<7}]: {:02X}H", name, dir, val))
                .monospace()
                .size(11.0),
        );
        let (r, _) = ui.allocate_exact_size(egui::Vec2::new(132.0, 16.0), egui::Sense::hover());
        let p = ui.painter();
        for bit in (0..8).rev() {
            let idx = 7 - bit;
            let cx = r.left() + 8.0 + (idx as f32) * 15.5;
            let on = ((val >> bit) & 1) != 0;
            draw_led_circle(p, egui::pos2(cx, r.center().y), 4.8, on, LED_GREEN_ON);
        }
    });
}
