use eframe::egui::{self, Color32, FontId, Margin, Rect, Sense, Stroke, StrokeKind, Vec2};

use crate::manuals::tutor::GuidedTutor;
use crate::sim::cpu8086::kit::{Key8086, Mda8086Kit};
use crate::sim::KitMode;
use crate::ui::board_8051::{
    draw_dot_matrix_grid, draw_ic_chip, draw_speaker_grille, draw_stepper_rotor,
    silkscreen_box_sized,
};
use crate::ui::theme::*;

pub fn draw_board_8086(
    ui: &mut egui::Ui,
    kit: &mut Mda8086Kit,
    tutor: &mut GuidedTutor,
    active_exp_id: &str,
    on_auto_wire: &mut bool,
) {
    let time_sec = ui.input(|i| i.time);

    let missing_hint = match active_exp_id {
        "8086_exp02" | "8086_exp03" | "8086_bonus_stepper" if !kit.cable_p3_led_7seg => {
            Some("Connect Application Port P3/P4 to drive FND1, LED11-LED14, and Stepper.")
        }
        "8086_bonus_dot" | "8086_bonus_adc_spk" if !kit.cable_dot_adc => {
            Some("Connect 8255A-CS1 Interface for Dot Matrix & ADC0804.")
        }
        _ => None,
    };

    if let Some(hint) = missing_hint {
        egui::Frame::new()
            .fill(Color32::from_rgb(0xFF, 0xF4, 0xC2))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0xB8, 0x86, 0x0B)))
            .inner_margin(Margin::symmetric(8, 4))
            .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.colored_label(Color32::from_rgb(0x7A, 0x4E, 0x00), format!("[!] {}", hint));
                    if retro_icon_button(ui, RetroIcon::AutoWire, "Auto-Wire Kit", false).clicked() {
                        *on_auto_wire = true;
                    }
                });
            });
        ui.add_space(4.0);
    }

    let board_frame = egui::Frame::new()
        .fill(PCB_GREEN)
        .stroke(Stroke::new(2.0_f32, PCB_DARK))
        .inner_margin(Margin::same(8));

    let resp = board_frame.show(ui, |ui| {
        let gap = 6.0_f32;
        ui.spacing_mut().item_spacing = Vec2::new(gap, gap);

        // Comfortable minimum width so 7-seg FND1, 16x2 LCD, 3 ICs, and 7-col L-keypad
        // never crush or clip (outer horizontal ScrollArea in app.rs handles narrow viewports).
        let avail_w = (ui.available_width() - 4.0).max(680.0);
        let rail_w = 108.0_f32;
        let main_w = (avail_w - rail_w - gap).max(560.0);

        // ================= TOP + MIDDLE BAND + FAR-RIGHT RAIL =================
        let top_h = 148.0_f32;
        let mid_h = 122.0_f32;
        let upper_h = top_h + gap + mid_h; // 276.0

        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(
                Vec2::new(main_w, upper_h),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    // --- TOP ROW: [FND1 + LED11..14] | [DOT MATRIX 8x8] | [MDA-8086 VER 9.1 LCD 16x2] ---
                    let inner_top_w = main_w - 2.0 * gap;
                    let w_fnd = (inner_top_w * 0.34).floor();
                    let w_dot = (inner_top_w * 0.24).floor();
                    let w_lcd = inner_top_w - w_fnd - w_dot;

                    ui.horizontal_top(|ui| {
                        silkscreen_box_sized(ui, "FND1 (19H) & LEDs (1BH)", w_fnd, top_h, |ui| {
                            ui.horizontal(|ui| {
                                let (seg_rect, _) =
                                    ui.allocate_exact_size(Vec2::new(48.0, 64.0), Sense::hover());
                                let p = ui.painter();
                                p.rect_filled(seg_rect, 2.0, Color32::from_rgb(0x16, 0x16, 0x18));
                                p.rect_stroke(
                                    seg_rect,
                                    2.0,
                                    Stroke::new(1.0_f32, PIN_SILVER),
                                    StrokeKind::Inside,
                                );
                                let raw = if kit.power_on && kit.cable_p3_led_7seg {
                                    kit.fnd1.raw_ca
                                } else {
                                    0xFF
                                };
                                draw_seven_seg_digit(
                                    p,
                                    seg_rect.shrink(3.0),
                                    raw,
                                    LED_RED_ON,
                                    Color32::from_rgb(0x36, 0x1E, 0x1E),
                                );
                                ui.vertical(|ui| {
                                    let ch_txt = kit
                                        .fnd1
                                        .decoded_char()
                                        .map(|c| format!("Digit: '{}'", c))
                                        .unwrap_or_else(|| "Custom".to_string());
                                    ui.label(
                                        egui::RichText::new(ch_txt)
                                            .color(SILKSCREEN)
                                            .monospace()
                                            .strong()
                                            .size(10.0),
                                    );
                                    ui.label(
                                        egui::RichText::new(format!("PA: {:02X}H", raw))
                                            .color(Color32::from_rgb(0xD0, 0xF0, 0xD0))
                                            .monospace()
                                            .size(9.5),
                                    );
                                    let p3_lbl = if kit.cable_p3_led_7seg {
                                        "P3/P4: ON"
                                    } else {
                                        "P3/P4: OFF"
                                    };
                                    if ui
                                        .add(
                                            egui::Button::new(
                                                egui::RichText::new(p3_lbl)
                                                    .size(9.0)
                                                    .color(Color32::WHITE),
                                            )
                                            .fill(if kit.cable_p3_led_7seg {
                                                Color32::from_rgb(0x2E, 0x7D, 0x32)
                                            } else {
                                                Color32::from_rgb(0x55, 0x55, 0x55)
                                            }),
                                        )
                                        .clicked()
                                    {
                                        kit.cable_p3_led_7seg = !kit.cable_p3_led_7seg;
                                    }
                                });
                            });

                            ui.add_space(4.0);
                            let leds = kit.led_states();
                            let (lr, _) = ui.allocate_exact_size(
                                Vec2::new(ui.available_width(), 30.0),
                                Sense::hover(),
                            );
                            let p = ui.painter();
                            for i in 0..4 {
                                let x = lr.left() + 16.0
                                    + (i as f32) * (lr.width() - 32.0).max(24.0) / 3.0;
                                draw_led_circle(
                                    p,
                                    egui::pos2(x, lr.top() + 9.0),
                                    6.5,
                                    leds[i],
                                    LED_RED_ON,
                                );
                                p.text(
                                    egui::pos2(x, lr.top() + 23.0),
                                    egui::Align2::CENTER_CENTER,
                                    format!("L{}", 11 + i),
                                    FontId::monospace(8.5),
                                    SILKSCREEN,
                                );
                            }
                        });

                        silkscreen_box_sized(ui, "DOT MATRIX (CS1)", w_dot, top_h, |ui| {
                            let side = ui.available_width().min(84.0);
                            let (mat_rect, _) = ui.allocate_exact_size(
                                Vec2::new(ui.available_width(), side),
                                Sense::hover(),
                            );
                            let box_rect = Rect::from_center_size(mat_rect.center(), Vec2::splat(side));
                            draw_dot_matrix_grid(
                                ui.painter(),
                                box_rect,
                                &kit.dot_matrix.brightness,
                                kit.power_on,
                            );
                            ui.add_space(3.0);
                            ui.vertical_centered(|ui| {
                                let lbl = if kit.cable_dot_adc { "CS1: ON" } else { "CS1: OFF" };
                                if ui
                                    .add(
                                        egui::Button::new(
                                            egui::RichText::new(lbl).size(9.0).color(Color32::WHITE),
                                        )
                                        .fill(if kit.cable_dot_adc {
                                            Color32::from_rgb(0x2E, 0x7D, 0x32)
                                        } else {
                                            Color32::from_rgb(0x55, 0x55, 0x55)
                                        }),
                                    )
                                    .clicked()
                                {
                                    kit.cable_dot_adc = !kit.cable_dot_adc;
                                }
                            });
                        });

                        // Authentic MDA-8086 VER 9.1 16x2 Backlit Green LCD + 3 vertical status LEDs
                        silkscreen_box_sized(ui, "MDA-8086 VER 9.1 | LCD (16x2)", w_lcd, top_h, |ui| {
                            ui.horizontal(|ui| {
                                // 3 vertical Red / Yellow / Green status LEDs on left of LCD bezel
                                let (led_col_r, _) =
                                    ui.allocate_exact_size(Vec2::new(14.0, 62.0), Sense::hover());
                                let lp = ui.painter();
                                let cx = led_col_r.center().x;
                                draw_led_circle(
                                    lp,
                                    egui::pos2(cx, led_col_r.top() + 12.0),
                                    4.2,
                                    kit.power_on,
                                    LED_RED_ON,
                                );
                                draw_led_circle(
                                    lp,
                                    egui::pos2(cx, led_col_r.top() + 31.0),
                                    4.2,
                                    kit.power_on && !kit.run_state.is_running(),
                                    TUTOR_AMBER,
                                );
                                draw_led_circle(
                                    lp,
                                    egui::pos2(cx, led_col_r.top() + 50.0),
                                    4.2,
                                    kit.power_on && kit.run_state.is_running(),
                                    LED_GREEN_ON,
                                );

                                let (lcd_rect, _) = ui.allocate_exact_size(
                                    Vec2::new(ui.available_width().max(110.0), 62.0),
                                    Sense::hover(),
                                );
                                let p = ui.painter();
                                p.rect_filled(lcd_rect, 2.0, Color32::from_rgb(0x1E, 0x26, 0x16));
                                let inner = lcd_rect.shrink(4.0);
                                let bg = if kit.power_on && kit.lcd.display_on {
                                    LCD_BG
                                } else {
                                    Color32::from_rgb(0x45, 0x4E, 0x36)
                                };
                                p.rect_filled(inner, 1.0, bg);
                                draw_bevel(p, inner, false);

                                if kit.power_on && kit.lcd.display_on {
                                    let font_sz =
                                        ((inner.width() - 12.0) / (16.0 * 0.62)).clamp(9.5, 13.0);
                                    let cp = p.with_clip_rect(inner);
                                    cp.text(
                                        egui::pos2(
                                            inner.left() + 6.0,
                                            inner.top() + inner.height() * 0.30,
                                        ),
                                        egui::Align2::LEFT_CENTER,
                                        kit.lcd.line_string(0),
                                        FontId::monospace(font_sz),
                                        LCD_INK,
                                    );
                                    cp.text(
                                        egui::pos2(
                                            inner.left() + 6.0,
                                            inner.top() + inner.height() * 0.72,
                                        ),
                                        egui::Align2::LEFT_CENTER,
                                        kit.lcd.line_string(1),
                                        FontId::monospace(font_sz),
                                        LCD_INK,
                                    );
                                }
                            });

                            ui.add_space(4.0);
                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new(format!(
                                        "CS:IP={:04X}:{:04X}  AX={:04X}  BX={:04X}",
                                        kit.cpu.cs, kit.cpu.ip, kit.cpu.ax, kit.cpu.bx
                                    ))
                                    .color(SILKSCREEN)
                                    .monospace()
                                    .size(9.5),
                                )
                                .truncate(),
                            );
                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new(format!(
                                        "CX={:04X}  DX={:04X}  FL={:04X}",
                                        kit.cpu.cx, kit.cpu.dx, kit.cpu.flags
                                    ))
                                    .color(Color32::from_rgb(0xC8, 0xE6, 0xC9))
                                    .monospace()
                                    .size(9.5),
                                )
                                .truncate(),
                            );
                        });
                    });

                    // --- MIDDLE ROW: [STEPPER MOTOR] | [CPU & 8255A MEMORY] ---
                    let w_mid_l = ((main_w - gap) * 0.34).floor();
                    let w_mid_r = main_w - gap - w_mid_l;

                    ui.horizontal_top(|ui| {
                        silkscreen_box_sized(ui, "STEPPING MOTOR (1DH)", w_mid_l, mid_h, |ui| {
                            ui.add_space(6.0);
                            ui.horizontal(|ui| {
                                let (sr, _) =
                                    ui.allocate_exact_size(Vec2::new(54.0, 54.0), Sense::hover());
                                draw_stepper_rotor(
                                    ui.painter(),
                                    sr,
                                    kit.stepper.angle_deg,
                                    kit.stepper.coil_bits,
                                );
                                ui.vertical(|ui| {
                                    ui.add_space(4.0);
                                    ui.label(
                                        egui::RichText::new(format!("Angle: {:.1}°", kit.stepper.angle_deg))
                                            .color(SILKSCREEN)
                                            .monospace()
                                            .size(10.0),
                                    );
                                    ui.label(
                                        egui::RichText::new(format!("Coils: {:04b}B", kit.stepper.coil_bits))
                                            .color(Color32::from_rgb(0xC8, 0xE6, 0xC9))
                                            .monospace()
                                            .size(9.5),
                                    );
                                });
                            });
                        });

                        silkscreen_box_sized(ui, "CPU & MEMORY (8086 + DUAL 8255A)", w_mid_r, mid_h, |ui| {
                            let (cr, _) = ui.allocate_exact_size(
                                Vec2::new(ui.available_width(), 54.0),
                                Sense::hover(),
                            );
                            let cp = ui.painter();
                            let ics = [
                                ("8086", "16-bit CPU"),
                                ("8255A-CS1", "18H-1EH"),
                                ("8255A-CS2", "19H-1FH"),
                            ];
                            let w3 = (cr.width() - 12.0) / 3.0;
                            for (i, (nm, sub)) in ics.iter().enumerate() {
                                let ir = Rect::from_min_size(
                                    egui::pos2(cr.left() + (i as f32) * (w3 + 6.0), cr.top() + 5.0),
                                    Vec2::new(w3, 44.0),
                                );
                                draw_ic_chip(cp, ir, nm, sub);
                            }
                            ui.add_space(6.0);
                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new(format!(
                                        "CS2 Ctrl={:02X}H | PA(19H)={:02X}H | PB(1BH)={:02X}H | PC(1DH)={:02X}H",
                                        kit.ppi_cs2.control_word,
                                        kit.ppi_cs2.effective_a(),
                                        kit.ppi_cs2.effective_b(),
                                        kit.ppi_cs2.effective_c(),
                                    ))
                                    .color(SILKSCREEN)
                                    .monospace()
                                    .size(9.5),
                                )
                                .truncate(),
                            );
                        });
                    });
                },
            );

            // --- FAR-RIGHT RAIL: POWER | SPEAKER | SELECT MODE | RESET ---
            // 4 boxes + 3 * gap(6) = 58 + 68 + 62 + 70 + 18 = 276.0 == upper_h
            ui.allocate_ui_with_layout(
                Vec2::new(rail_w, upper_h),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    silkscreen_box_sized(ui, "POWER", rail_w, 58.0, |ui| {
                        let pwr_txt = if kit.power_on { "ON" } else { "OFF" };
                        let pwr_col = if kit.power_on {
                            Color32::from_rgb(0x16, 0x7A, 0x35)
                        } else {
                            Color32::from_rgb(0x88, 0x1E, 0x1E)
                        };
                        if ui
                            .add_sized(
                                Vec2::new(ui.available_width(), 24.0),
                                egui::Button::new(egui::RichText::new(pwr_txt).color(Color32::WHITE).strong())
                                    .fill(pwr_col)
                                    .stroke(Stroke::new(1.0_f32, Color32::WHITE)),
                            )
                            .clicked()
                        {
                            kit.set_power(!kit.power_on);
                        }
                    });

                    silkscreen_box_sized(ui, "SPEAKER", rail_w, 68.0, |ui| {
                        let active = kit.power_on && kit.speaker.is_active();
                        ui.horizontal(|ui| {
                            let (r, _) = ui.allocate_exact_size(Vec2::new(34.0, 34.0), Sense::hover());
                            draw_speaker_grille(ui.painter(), r, active);
                            ui.label(
                                egui::RichText::new(if active {
                                    format!("{:.0}\nHz", kit.speaker.estimated_hz)
                                } else {
                                    "Idle".to_string()
                                })
                                .color(if active { LED_GREEN_ON } else { SILKSCREEN })
                                .monospace()
                                .size(9.5),
                            );
                        });
                    });

                    silkscreen_box_sized(ui, "SELECT MODE", rail_w, 62.0, |ui| {
                        let is_kit = kit.mode == KitMode::Kit;
                        let lbl = if is_kit { "MODE: KIT" } else { "MODE: PC" };
                        let r = ui.add_sized(
                            Vec2::new(ui.available_width(), 26.0),
                            egui::Button::new(
                                egui::RichText::new(lbl)
                                    .color(if is_kit { Color32::BLACK } else { Color32::WHITE })
                                    .strong()
                                    .size(10.0),
                            )
                            .fill(if is_kit {
                                Color32::from_rgb(0xFF, 0xD5, 0x4F)
                            } else {
                                MIDAS_NAVY
                            })
                            .stroke(Stroke::new(1.0_f32, Color32::WHITE)),
                        );
                        if tutor.needs_8086_kit_mode() {
                            draw_tutor_pulse(ui.painter(), r.rect, time_sec);
                        }
                        if r.clicked() {
                            let next = match kit.mode {
                                KitMode::Kit => KitMode::Pc,
                                KitMode::Pc => KitMode::Kit,
                            };
                            kit.set_mode(next);
                            tutor.on_8086_kit_mode(kit.mode == KitMode::Kit);
                        }
                    });

                    silkscreen_box_sized(ui, "RESET", rail_w, 70.0, |ui| {
                        let rr = ui.add_sized(
                            Vec2::new(ui.available_width(), 34.0),
                            egui::Button::new(
                                egui::RichText::new("RES")
                                    .color(Color32::WHITE)
                                    .strong()
                                    .size(12.0),
                            )
                            .fill(Color32::from_rgb(0xC6, 0x28, 0x28))
                            .stroke(Stroke::new(1.0_f32, Color32::WHITE)),
                        );
                        if tutor.target_key_8086() == Some(Key8086::Res) {
                            draw_tutor_pulse(ui.painter(), rr.rect, time_sec);
                        }
                        if rr.clicked() {
                            kit.press_key(Key8086::Res);
                            tutor.on_8086_key(Key8086::Res);
                        }
                    });
                },
            );
        });

        // ================= BOTTOM BAND: [A/D CONVERTER] | [MDA-8086 L-SHAPED KEYPAD] =================
        let bot_h = 176.0_f32;
        let w_bot_l = ((avail_w - gap) * 0.37).floor();
        let w_bot_r = avail_w - gap - w_bot_l;

        ui.horizontal_top(|ui| {
            silkscreen_box_sized(ui, "A/D CONVERTER (ADC0804) & I/O MAP", w_bot_l, bot_h, |ui| {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("ADC V:").color(SILKSCREEN).size(10.0));
                    let sw = (ui.available_width() - 56.0).clamp(56.0, 140.0);
                    ui.spacing_mut().slider_width = sw;
                    ui.add(
                        egui::Slider::new(&mut kit.adc.analog_volts, 0.0..=5.0)
                            .fixed_decimals(2)
                            .suffix("V"),
                    );
                });
                ui.label(
                    egui::RichText::new(format!("Sample: {:02X}H ({})", kit.adc.sample(), kit.adc.sample()))
                        .color(Color32::from_rgb(0xD8, 0xF5, 0xDC))
                        .monospace()
                        .size(10.0),
                );
                ui.add_space(6.0);
                ui.label(
                    egui::RichText::new(
                        "8255-CS1: 18H/1AH/1CH/1EH\n8255-CS2: 19H(FND1),1BH(LED)\n          1DH(Step),1FH(Ctrl)\nLCD Ports: 00H(Cmd), 02H(Dat)",
                    )
                    .color(Color32::from_rgb(0xC8, 0xE6, 0xC9))
                    .monospace()
                    .size(9.2),
                );
            });

            silkscreen_box_sized(ui, "MDA-8086 KEYPAD (MON, :, FN & 0-F)", w_bot_r, bot_h, |ui| {
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(format!(
                            "Monitor Addr: {:04X}:{:04X}  |  GO Start: {:04X}:{:04X}",
                            kit.edit_seg, kit.edit_addr, kit.entry_seg, kit.entry_addr
                        ))
                        .color(SILKSCREEN)
                        .monospace()
                        .size(9.5),
                    )
                    .truncate(),
                );

                // Exact L-shaped physical MDA-8086 VER 9.1 keypad from hardware photo:
                // Row 0: [   ] [ GO] [STP] [ C ] [ D ] [ E ] [ F ]
                // Row 1: [   ] [ + ] [REG] [ 8 ] [ 9 ] [ A ] [ B ]
                // Row 2: [   ] [ - ] [ DA] [ 4 ] [ 5 ] [ 6 ] [ 7 ]
                // Row 3: [MON] [ : ] [ AD] [ 0 ] [ 1 ] [ 2 ] [ 3 ]
                let rows: [[Option<Key8086>; 7]; 4] = [
                    [None, Some(Key8086::Go), Some(Key8086::Stp), Some(Key8086::Hex(0xC)), Some(Key8086::Hex(0xD)), Some(Key8086::Hex(0xE)), Some(Key8086::Hex(0xF))],
                    [None, Some(Key8086::Plus), Some(Key8086::Reg), Some(Key8086::Hex(0x8)), Some(Key8086::Hex(0x9)), Some(Key8086::Hex(0xA)), Some(Key8086::Hex(0xB))],
                    [None, Some(Key8086::Minus), Some(Key8086::Da), Some(Key8086::Hex(0x4)), Some(Key8086::Hex(0x5)), Some(Key8086::Hex(0x6)), Some(Key8086::Hex(0x7))],
                    [Some(Key8086::Mon), Some(Key8086::Colon), Some(Key8086::Ad), Some(Key8086::Hex(0x0)), Some(Key8086::Hex(0x1)), Some(Key8086::Hex(0x2)), Some(Key8086::Hex(0x3))],
                ];

                let key_gap = 4.0_f32;
                ui.spacing_mut().item_spacing = Vec2::new(key_gap, key_gap);
                let key_w = ((ui.available_width() - 6.0 * key_gap) / 7.0).max(32.0);
                let key_h = 28.0_f32;

                for row in rows {
                    ui.horizontal(|ui| {
                        for cell in row {
                            let Some(key) = cell else {
                                ui.allocate_exact_size(Vec2::new(key_w, key_h), Sense::hover());
                                continue;
                            };
                            let is_fn = !matches!(key, Key8086::Hex(_));
                            let fill = if key == Key8086::Mon {
                                Color32::from_rgb(0x8E, 0x24, 0x24)
                            } else if is_fn {
                                Color32::from_rgb(0x2F, 0x3A, 0x4A)
                            } else {
                                Color32::from_rgb(0xEB, 0xE7, 0xDE)
                            };
                            let fg = if is_fn { Color32::WHITE } else { TEXT_DARK };
                            let resp = ui.add_sized(
                                Vec2::new(key_w, key_h),
                                egui::Button::new(
                                    egui::RichText::new(key.label())
                                        .color(fg)
                                        .monospace()
                                        .strong()
                                        .size(11.0),
                                )
                                .fill(fill)
                                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0x22, 0x22, 0x22))),
                            );
                            if tutor.target_key_8086() == Some(key) {
                                draw_tutor_pulse(ui.painter(), resp.rect, time_sec);
                            }
                            if resp.clicked() {
                                kit.press_key(key);
                                tutor.on_8086_key(key);
                            }
                        }
                    });
                }
            });
        });

        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new("MIDAS ENGINEERING Co., LTD.   |   MDA-8086 VER 9.1")
                    .color(SILKSCREEN)
                    .strong()
                    .monospace()
                    .size(10.5),
            );
        });
    });

    draw_bevel(ui.painter(), resp.response.rect, true);
}
