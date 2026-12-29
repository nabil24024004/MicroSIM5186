use eframe::egui::{self, Color32, FontId, Margin, Rect, Sense, Stroke, StrokeKind, Vec2};

use crate::manuals::tutor::GuidedTutor;
use crate::sim::cpu8051::kit::{Key8051, Mda8051Kit};
use crate::sim::KitMode;
use crate::ui::theme::*;

pub fn draw_board_8051(
    ui: &mut egui::Ui,
    kit: &mut Mda8051Kit,
    tutor: &mut GuidedTutor,
    active_exp_id: &str,
    on_auto_wire: &mut bool,
) {
    let time_sec = ui.input(|i| i.time);

    let missing_hint = match active_exp_id {
        "8051_exp02" if !kit.cable_ja_jb => {
            Some("Experiment 02 requires Cable JA <-> JB connected to link DIP1 & LED2..LED5.")
        }
        "8051_exp03" if !kit.cable_jb_jc || !kit.switch_p0_12v || !kit.switch_p1_12v => {
            Some("Experiment 03 requires Cable JB <-> JC connected AND P0/P1 +12V switches ON.")
        }
        "8051_bonus_stepper" if !kit.cable_jd_stepper => {
            Some("Bonus Exp 05 requires Stepper Connector JD connected.")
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

        // Comfortable minimum width so silkscreen labels, 16x2 LCD, 4 ICs, and 6-col keypad
        // never crush or clip (outer horizontal ScrollArea in app.rs handles narrow viewports).
        let avail_w = (ui.available_width() - 4.0).max(680.0);
        let rail_w = 108.0_f32;
        let main_w = (avail_w - rail_w - gap).max(560.0);

        // ================= TOP + MIDDLE BAND + FAR-RIGHT RAIL =================
        let top_h = 154.0_f32;
        let mid_top_h = 74.0_f32;
        let mid_bot_h = 78.0_f32;
        let mid_h = mid_top_h + gap + mid_bot_h; // 158.0
        let upper_h = top_h + gap + mid_h; // 318.0

        ui.horizontal_top(|ui| {
            // Left + Center Main Board Area
            ui.allocate_ui_with_layout(
                Vec2::new(main_w, upper_h),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    // --- TOP ROW: [I/O PORT] | [DOT MATRIX 8x8] | [MDA-EMS51 + LCD 16x2] ---
                    let inner_top_w = main_w - 2.0 * gap;
                    let w_io = (inner_top_w * 0.32).floor();
                    let w_dot = (inner_top_w * 0.25).floor();
                    let w_lcd = inner_top_w - w_io - w_dot;

                    ui.horizontal_top(|ui| {
                        silkscreen_box_sized(ui, "I/O PORT (JA<->JB)", w_io, top_h, |ui| {
                            let leds = kit.led_states();
                            let (led_rect, _) = ui.allocate_exact_size(
                                Vec2::new(ui.available_width(), 28.0),
                                Sense::hover(),
                            );
                            let painter = ui.painter();
                            for i in 0..4 {
                                let x = led_rect.left() + 16.0
                                    + (i as f32) * (led_rect.width() - 32.0).max(24.0) / 3.0;
                                draw_led_circle(
                                    painter,
                                    egui::pos2(x, led_rect.top() + 8.0),
                                    6.0,
                                    leds[i],
                                    LED_RED_ON,
                                );
                                painter.text(
                                    egui::pos2(x, led_rect.top() + 21.0),
                                    egui::Align2::CENTER_CENTER,
                                    format!("L{}", i + 2),
                                    FontId::monospace(8.5),
                                    SILKSCREEN,
                                );
                            }

                            ui.vertical_centered(|ui| {
                                draw_apem_dip_switch(ui, &mut kit.dip_switches);
                            });

                            ui.vertical_centered(|ui| {
                                let cable_lbl = if kit.cable_ja_jb { "JA<->JB: ON" } else { "JA<->JB: OFF" };
                                if ui
                                    .add(
                                        egui::Button::new(
                                            egui::RichText::new(cable_lbl).size(9.5).color(Color32::WHITE),
                                        )
                                        .fill(if kit.cable_ja_jb {
                                            Color32::from_rgb(0x2E, 0x7D, 0x32)
                                        } else {
                                            Color32::from_rgb(0x55, 0x55, 0x55)
                                        }),
                                    )
                                    .clicked()
                                {
                                    kit.cable_ja_jb = !kit.cable_ja_jb;
                                }
                            });
                        });

                        silkscreen_box_sized(ui, "DOT MATRIX (8x8)", w_dot, top_h, |ui| {
                            let avail = ui.available_size();
                            let side = avail.x.min(avail.y.max(108.0)).min(116.0);
                            let (mat_rect, _) = ui.allocate_exact_size(
                                Vec2::new(avail.x, avail.y.max(side)),
                                Sense::hover(),
                            );
                            let box_rect = Rect::from_center_size(mat_rect.center(), Vec2::splat(side));
                            draw_dot_matrix_grid(
                                ui.painter(),
                                box_rect,
                                &kit.dot_matrix.brightness,
                                kit.power_on,
                            );
                        });

                        silkscreen_box_sized(ui, "MDA-EMS51 VER 6.1 | LCD 16x2", w_lcd, top_h, |ui| {
                            let (lcd_rect, _) = ui.allocate_exact_size(
                                Vec2::new(ui.available_width(), 62.0),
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
                                let font_sz = ((inner.width() - 12.0) / (16.0 * 0.62)).clamp(9.5, 13.5);
                                let lp = p.with_clip_rect(inner);
                                lp.text(
                                    egui::pos2(inner.left() + 6.0, inner.top() + inner.height() * 0.30),
                                    egui::Align2::LEFT_CENTER,
                                    kit.lcd.line_string(0),
                                    FontId::monospace(font_sz),
                                    LCD_INK,
                                );
                                lp.text(
                                    egui::pos2(inner.left() + 6.0, inner.top() + inner.height() * 0.72),
                                    egui::Align2::LEFT_CENTER,
                                    kit.lcd.line_string(1),
                                    FontId::monospace(font_sz),
                                    LCD_INK,
                                );
                            }
                            ui.add_space(6.0);
                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new(format!(
                                        "PC: {:04X}H   SP: {:02X}H",
                                        kit.cpu.pc,
                                        kit.cpu.sp()
                                    ))
                                    .color(SILKSCREEN)
                                    .monospace()
                                    .size(10.0),
                                )
                                .truncate(),
                            );
                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new("CLK: 11.0592 MHz  |  8051 MCU")
                                        .color(Color32::from_rgb(0xC8, 0xE6, 0xC9))
                                        .monospace()
                                        .size(9.5),
                                )
                                .truncate(),
                            );
                        });
                    });

                    // --- MIDDLE ROW: [STEPPER + D/A & A/D] | [CPU & MEMORY] ---
                    let w_mid_l = ((main_w - gap) * 0.45).floor();
                    let w_mid_r = main_w - gap - w_mid_l;

                    ui.horizontal_top(|ui| {
                        ui.allocate_ui_with_layout(
                            Vec2::new(w_mid_l, mid_h),
                            egui::Layout::top_down(egui::Align::Min),
                            |ui| {
                                silkscreen_box_sized(ui, "STEPPING MOTOR (JD)", w_mid_l, mid_top_h, |ui| {
                                    ui.horizontal(|ui| {
                                        let (r, _) =
                                            ui.allocate_exact_size(Vec2::new(40.0, 40.0), Sense::hover());
                                        draw_stepper_rotor(
                                            ui.painter(),
                                            r,
                                            kit.stepper.angle_deg,
                                            kit.stepper.coil_bits,
                                        );
                                        ui.vertical(|ui| {
                                            ui.label(
                                                egui::RichText::new(format!(
                                                    "{:.1}° ({:04b})",
                                                    kit.stepper.angle_deg, kit.stepper.coil_bits
                                                ))
                                                .color(SILKSCREEN)
                                                .monospace()
                                                .size(9.5),
                                            );
                                            let lbl = if kit.cable_jd_stepper {
                                                "JD: PLUGGED"
                                            } else {
                                                "JD: OPEN"
                                            };
                                            if ui
                                                .add(
                                                    egui::Button::new(
                                                        egui::RichText::new(lbl)
                                                            .size(9.0)
                                                            .color(Color32::WHITE),
                                                    )
                                                    .fill(if kit.cable_jd_stepper {
                                                        Color32::from_rgb(0x2E, 0x7D, 0x32)
                                                    } else {
                                                        Color32::from_rgb(0x55, 0x55, 0x55)
                                                    }),
                                                )
                                                .clicked()
                                            {
                                                kit.cable_jd_stepper = !kit.cable_jd_stepper;
                                            }
                                        });
                                    });
                                });

                                silkscreen_box_sized(ui, "D/A (DAC0800) & A/D (ADC0804)", w_mid_l, mid_bot_h, |ui| {
                                    ui.horizontal(|ui| {
                                        let lbl_jc = if kit.cable_jb_jc {
                                            "JB<->JC: ON"
                                        } else {
                                            "JB<->JC: OFF"
                                        };
                                        if ui
                                            .add(
                                                egui::Button::new(
                                                    egui::RichText::new(lbl_jc)
                                                        .size(9.0)
                                                        .color(Color32::WHITE),
                                                )
                                                .fill(if kit.cable_jb_jc {
                                                    Color32::from_rgb(0x2E, 0x7D, 0x32)
                                                } else {
                                                    Color32::from_rgb(0x55, 0x55, 0x55)
                                                }),
                                            )
                                            .clicked()
                                        {
                                            kit.cable_jb_jc = !kit.cable_jb_jc;
                                            kit.sync_power_flags();
                                        }
                                        ui.label(
                                            egui::RichText::new(format!(
                                                "DAC: {:02X}H",
                                                kit.dc_motor.dac_value
                                            ))
                                            .color(SILKSCREEN)
                                            .monospace()
                                            .size(9.5),
                                        );
                                    });
                                    ui.horizontal(|ui| {
                                        ui.label(egui::RichText::new("ADC V:").color(SILKSCREEN).size(9.5));
                                        let sw = (ui.available_width() - 56.0).clamp(54.0, 140.0);
                                        ui.spacing_mut().slider_width = sw;
                                        ui.add(
                                            egui::Slider::new(&mut kit.adc.analog_volts, 0.0..=5.0)
                                                .fixed_decimals(2)
                                                .suffix("V"),
                                        );
                                    });
                                });
                            },
                        );

                        silkscreen_box_sized(ui, "CPU & MEMORY (8051 / ROM / RAM)", w_mid_r, mid_h, |ui| {
                            let (r, _) = ui.allocate_exact_size(
                                Vec2::new(ui.available_width(), 68.0),
                                Sense::hover(),
                            );
                            let p = ui.painter();
                            let chips = [
                                ("8051", "CPU"),
                                ("74LS373", "LATCH"),
                                ("27256", "ROM"),
                                ("62256", "RAM"),
                            ];
                            let cw = (r.width() - 18.0) / 4.0;
                            for (i, (name, role)) in chips.iter().enumerate() {
                                let cr = Rect::from_min_size(
                                    egui::pos2(r.left() + (i as f32) * (cw + 6.0), r.top() + 5.0),
                                    Vec2::new(cw, 58.0),
                                );
                                draw_ic_chip(p, cr, name, role);
                            }
                            ui.add_space(6.0);
                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new(format!(
                                        "A={:02X}H  B={:02X}H  PSW={:02X}H  DPTR={:04X}H",
                                        kit.cpu.acc(),
                                        kit.cpu.b_reg(),
                                        kit.cpu.psw(),
                                        kit.cpu.dptr()
                                    ))
                                    .color(SILKSCREEN)
                                    .monospace()
                                    .size(10.0),
                                )
                                .truncate(),
                            );
                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new(format!(
                                        "8255A: C008H (LCD) | C014H (Dot Matrix) | ADC: {:02X}H",
                                        kit.adc.sample()
                                    ))
                                    .color(Color32::from_rgb(0xB8, 0xDF, 0xBE))
                                    .monospace()
                                    .size(9.5),
                                )
                                .truncate(),
                            );
                        });
                    });
                },
            );

            // --- FAR-RIGHT RAIL: POWER | SPEAKER | SELECT MODE (P1) | RESET ---
            // 4 boxes + 3 * gap(6) = 60 + 76 + 68 + 96 + 18 = 318.0 == upper_h
            ui.allocate_ui_with_layout(
                Vec2::new(rail_w, upper_h),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    silkscreen_box_sized(ui, "POWER", rail_w, 60.0, |ui| {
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

                    silkscreen_box_sized(ui, "SPEAKER", rail_w, 76.0, |ui| {
                        let active = kit.power_on && kit.speaker.is_active();
                        ui.horizontal(|ui| {
                            let (r, _) = ui.allocate_exact_size(Vec2::new(36.0, 36.0), Sense::hover());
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

                    silkscreen_box_sized(ui, "SELECT MODE", rail_w, 68.0, |ui| {
                        let is_kit = kit.mode == KitMode::Kit;
                        let lbl = if is_kit { "P1: KIT" } else { "P1: PC" };
                        let r = ui.add_sized(
                            Vec2::new(ui.available_width(), 28.0),
                            egui::Button::new(
                                egui::RichText::new(lbl)
                                    .color(if is_kit { Color32::BLACK } else { Color32::WHITE })
                                    .strong()
                                    .size(10.5),
                            )
                            .fill(if is_kit {
                                Color32::from_rgb(0xFF, 0xD5, 0x4F)
                            } else {
                                MIDAS_NAVY
                            })
                            .stroke(Stroke::new(1.0_f32, Color32::WHITE)),
                        );
                        if tutor.needs_8051_kit_mode() {
                            draw_tutor_pulse(ui.painter(), r.rect, time_sec);
                        }
                        if r.clicked() {
                            let next = match kit.mode {
                                KitMode::Kit => KitMode::Pc,
                                KitMode::Pc => KitMode::Kit,
                            };
                            kit.set_mode(next);
                            tutor.on_8051_kit_mode(kit.mode == KitMode::Kit);
                        }
                    });

                    silkscreen_box_sized(ui, "RESET", rail_w, 96.0, |ui| {
                        ui.add_space(6.0);
                        let rr = ui.add_sized(
                            Vec2::new(ui.available_width(), 38.0),
                            egui::Button::new(
                                egui::RichText::new("RES")
                                    .color(Color32::WHITE)
                                    .strong()
                                    .size(12.0),
                            )
                            .fill(Color32::from_rgb(0xC6, 0x28, 0x28))
                            .stroke(Stroke::new(1.0_f32, Color32::WHITE)),
                        );
                        if tutor.target_key_8051() == Some(Key8051::Res) {
                            draw_tutor_pulse(ui.painter(), rr.rect, time_sec);
                        }
                        if rr.clicked() {
                            kit.press_key(Key8051::Res);
                            tutor.on_8051_key(Key8051::Res);
                        }
                        ui.vertical_centered(|ui| {
                            ui.label(
                                egui::RichText::new("HW Reset")
                                    .color(Color32::from_rgb(0xB8, 0xDF, 0xBE))
                                    .monospace()
                                    .size(8.5),
                            );
                        });
                    });
                },
            );
        });

        // ================= BOTTOM BAND: [D.C MOTOR] | [24-KEY KEYPAD] =================
        let bot_h = 176.0_f32;
        let w_bot_l = ((avail_w - gap) * 0.42).floor();
        let w_bot_r = avail_w - gap - w_bot_l;

        ui.horizontal_top(|ui| {
            silkscreen_box_sized(ui, "D.C MOTOR (OPTICAL ENCODER -> T0)", w_bot_l, bot_h, |ui| {
                ui.horizontal(|ui| {
                    let (mr, _) = ui.allocate_exact_size(Vec2::new(76.0, 76.0), Sense::hover());
                    draw_dc_motor_wheel(ui.painter(), mr, kit.dc_motor.angle_deg, kit.dc_motor.rpm > 5.0);

                    ui.vertical(|ui| {
                        ui.label(
                            egui::RichText::new(format!(
                                "{:.0} RPM  ({:.0} pps)",
                                kit.dc_motor.rpm, kit.dc_motor.current_pps
                            ))
                            .color(SILKSCREEN)
                            .monospace()
                            .size(10.5),
                        );
                        ui.label(
                            egui::RichText::new(format!(
                                "V_DAC: {:.2}V  (DA={:02X}H)",
                                kit.dc_motor.analog_volts, kit.dc_motor.dac_value
                            ))
                            .color(Color32::from_rgb(0xD8, 0xF5, 0xDC))
                            .monospace()
                            .size(10.0),
                        );
                        ui.add_space(2.0);
                        let lbl_12v = if kit.switch_p0_12v && kit.switch_p1_12v {
                            "P0/P1: +12V ON"
                        } else {
                            "P0/P1: +12V OFF"
                        };
                        if ui
                            .add(
                                egui::Button::new(
                                    egui::RichText::new(lbl_12v).size(9.5).color(Color32::WHITE),
                                )
                                .fill(if kit.switch_p0_12v && kit.switch_p1_12v {
                                    Color32::from_rgb(0xB7, 0x1C, 0x1C)
                                } else {
                                    Color32::from_rgb(0x55, 0x55, 0x55)
                                }),
                            )
                            .clicked()
                        {
                            let next = !(kit.switch_p0_12v && kit.switch_p1_12v);
                            kit.switch_p0_12v = next;
                            kit.switch_p1_12v = next;
                            kit.sync_power_flags();
                        }
                    });
                });

                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("Motor Load:").color(SILKSCREEN).size(10.0));
                    let sw = (ui.available_width() - 56.0).clamp(60.0, 150.0);
                    ui.spacing_mut().slider_width = sw;
                    ui.add(
                        egui::Slider::new(&mut kit.dc_motor.load_torque, 0.0..=1.0)
                            .fixed_decimals(2)
                            .show_value(true),
                    );
                });
            });

            silkscreen_box_sized(ui, "KEYBOARD (16 HEX + 8 FUNCTION)", w_bot_r, bot_h, |ui| {
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(format!(
                            "Monitor Addr: {:04X}H  |  GO Start: {:04X}H",
                            kit.edit_addr, kit.entry_addr
                        ))
                        .color(SILKSCREEN)
                        .monospace()
                        .size(9.5),
                    )
                    .truncate(),
                );
                let rows = [
                    [Key8051::T0, Key8051::Stp, Key8051::Hex(0xC), Key8051::Hex(0xD), Key8051::Hex(0xE), Key8051::Hex(0xF)],
                    [Key8051::Int, Key8051::Go, Key8051::Hex(0x8), Key8051::Hex(0x9), Key8051::Hex(0xA), Key8051::Hex(0xB)],
                    [Key8051::Plus, Key8051::Da, Key8051::Hex(0x4), Key8051::Hex(0x5), Key8051::Hex(0x6), Key8051::Hex(0x7)],
                    [Key8051::Minus, Key8051::Ad, Key8051::Hex(0x0), Key8051::Hex(0x1), Key8051::Hex(0x2), Key8051::Hex(0x3)],
                ];

                let key_gap = 4.0_f32;
                ui.spacing_mut().item_spacing = Vec2::new(key_gap, key_gap);
                let key_w = ((ui.available_width() - 5.0 * key_gap) / 6.0).max(34.0);
                let key_h = 28.0_f32;
                for row in rows {
                    ui.horizontal(|ui| {
                        for key in row {
                            let is_fn = !matches!(key, Key8051::Hex(_));
                            let fill = if is_fn {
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
                                        .size(11.5),
                                )
                                .fill(fill)
                                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0x22, 0x22, 0x22))),
                            );
                            if tutor.target_key_8051() == Some(key) {
                                draw_tutor_pulse(ui.painter(), resp.rect, time_sec);
                            }
                            if resp.clicked() {
                                kit.press_key(key);
                                tutor.on_8051_key(key);
                            }
                        }
                    });
                }
            });
        });

        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new("MIDAS ENGINEERING Co., LTD.   |   MDA-EMS51 VER 6.1")
                    .color(SILKSCREEN)
                    .strong()
                    .monospace()
                    .size(10.5),
            );
        });
    });

    draw_bevel(ui.painter(), resp.response.rect, true);
}

pub fn silkscreen_box_sized(
    ui: &mut egui::Ui,
    title: &str,
    width: f32,
    min_height: f32,
    add: impl FnOnce(&mut egui::Ui),
) {
    let w = width.max(60.0);
    ui.allocate_ui_with_layout(
        Vec2::new(w, min_height),
        egui::Layout::top_down(egui::Align::Min),
        |ui| {
            ui.set_min_width(w);
            ui.set_max_width(w);
            let f = egui::Frame::new()
                .fill(PCB_DARK)
                .stroke(Stroke::new(
                    1.0_f32,
                    Color32::from_rgba_unmultiplied(232, 245, 234, 135),
                ))
                .inner_margin(Margin::same(5));
            f.show(ui, |ui| {
                ui.spacing_mut().item_spacing = Vec2::new(5.0, 4.0);
                let inner_w = (w - 12.0).max(40.0);
                let inner_h = (min_height - 12.0).max(24.0);
                ui.set_min_width(inner_w);
                ui.set_max_width(inner_w);
                ui.set_min_height(inner_h);
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(title)
                            .color(SILKSCREEN)
                            .monospace()
                            .strong()
                            .size(9.5),
                    )
                    .truncate(),
                );
                ui.add_space(2.0);
                add(ui);
            });
        },
    );
}

/// Draw a DIP IC package with metallic pins and pin-1 notch.
pub fn draw_ic_chip(painter: &egui::Painter, rect: Rect, name: &str, role: &str) {
    // Metallic DIP pins protruding top & bottom
    let pin_count = ((rect.width() / 10.0).round() as usize).clamp(4, 8);
    let pin_pad = 6.0_f32;
    let span = (rect.width() - pin_pad * 2.0).max(8.0);
    for i in 0..pin_count {
        let t = if pin_count > 1 {
            i as f32 / (pin_count - 1) as f32
        } else {
            0.5
        };
        let px = rect.left() + pin_pad + t * span;
        painter.line_segment(
            [egui::pos2(px, rect.top() - 3.5), egui::pos2(px, rect.top())],
            Stroke::new(1.5_f32, PIN_SILVER),
        );
        painter.line_segment(
            [egui::pos2(px, rect.bottom()), egui::pos2(px, rect.bottom() + 3.5)],
            Stroke::new(1.5_f32, PIN_SILVER),
        );
    }

    painter.rect_filled(rect, 2.0, IC_BLACK);
    painter.rect_stroke(
        rect,
        2.0,
        Stroke::new(1.0_f32, PIN_SILVER),
        StrokeKind::Inside,
    );
    // Pin-1 orientation dot on left edge
    painter.circle_filled(
        egui::pos2(rect.left() + 5.0, rect.center().y),
        1.8,
        Color32::from_rgb(0x66, 0x6E, 0x74),
    );
    let cp = painter.with_clip_rect(rect.shrink(2.0));
    cp.text(
        rect.center() - Vec2::new(0.0, 7.0),
        egui::Align2::CENTER_CENTER,
        name,
        FontId::monospace(9.5),
        Color32::WHITE,
    );
    cp.text(
        rect.center() + Vec2::new(0.0, 8.0),
        egui::Align2::CENTER_CENTER,
        role,
        FontId::monospace(8.0),
        Color32::from_rgb(0xAA, 0xCC, 0xAA),
    );
}

pub fn draw_dot_matrix_grid(
    painter: &egui::Painter,
    box_rect: Rect,
    brightness: &[[f32; 8]; 8],
    power_on: bool,
) {
    painter.rect_filled(box_rect, 2.0, Color32::from_rgb(0x16, 0x18, 0x1A));
    painter.rect_stroke(
        box_rect,
        2.0,
        Stroke::new(1.0_f32, Color32::from_rgb(0x66, 0x66, 0x66)),
        StrokeKind::Inside,
    );
    let cell = (box_rect.width() - 6.0) / 8.0;
    for r in 0..8 {
        for c in 0..8 {
            let b = brightness[r][c];
            let cx = box_rect.left() + 3.0 + (c as f32 + 0.5) * cell;
            let cy = box_rect.top() + 3.0 + (r as f32 + 0.5) * cell;
            let col = if power_on && b > 0.05 {
                Color32::from_rgb((60.0 + b * 195.0) as u8, (20.0 + b * 40.0) as u8, 20)
            } else {
                Color32::from_rgb(0x36, 0x20, 0x20)
            };
            painter.circle_filled(egui::pos2(cx, cy), (cell * 0.36).max(2.0), col);
        }
    }
}

pub fn draw_speaker_grille(painter: &egui::Painter, rect: Rect, active: bool) {
    let rad = (rect.width().min(rect.height()) * 0.44).max(12.0);
    painter.circle_filled(rect.center(), rad, IC_BLACK);
    painter.circle_stroke(
        rect.center(),
        rad,
        Stroke::new(1.5_f32, if active { LED_GREEN_ON } else { PIN_SILVER }),
    );
    for r_ring in [rad * 0.35, rad * 0.68] {
        painter.circle_stroke(
            rect.center(),
            r_ring,
            Stroke::new(1.0_f32, Color32::from_rgb(0x55, 0x55, 0x55)),
        );
    }
}

pub fn draw_dc_motor_wheel(painter: &egui::Painter, rect: Rect, angle_deg: f32, spinning: bool) {
    let c = rect.center();
    let rad = (rect.width().min(rect.height()) * 0.44).max(16.0);
    painter.circle_filled(c, rad, Color32::from_rgb(0x26, 0x2A, 0x30));
    painter.circle_stroke(
        c,
        rad,
        Stroke::new(2.0_f32, if spinning { LED_GREEN_ON } else { PIN_SILVER }),
    );
    let base_rad = angle_deg.to_radians();
    for i in 0..4 {
        let a = base_rad + (i as f32) * std::f32::consts::FRAC_PI_2;
        let end = c + Vec2::new(a.cos(), a.sin()) * (rad - 3.0);
        painter.line_segment(
            [c, end],
            Stroke::new(
                2.5_f32,
                if i == 0 {
                    Color32::from_rgb(0xFF, 0xB3, 0x00)
                } else {
                    PIN_SILVER
                },
            ),
        );
    }
    painter.circle_filled(c, 5.0, Color32::from_rgb(0xAA, 0xAA, 0xAA));
}

pub fn draw_stepper_rotor(painter: &egui::Painter, rect: Rect, angle_deg: f32, coil_bits: u8) {
    let c = rect.center();
    let rad = (rect.width().min(rect.height()) * 0.42).max(14.0);
    painter.circle_filled(c, rad, Color32::from_rgb(0x22, 0x24, 0x28));
    painter.circle_stroke(c, rad, Stroke::new(1.5_f32, PIN_SILVER));

    for i in 0..4 {
        let a = (i as f32) * std::f32::consts::FRAC_PI_2;
        let pos = c + Vec2::new(a.cos(), a.sin()) * (rad - 4.0);
        let on = ((coil_bits >> i) & 1) != 0;
        painter.circle_filled(
            pos,
            2.5,
            if on {
                TUTOR_AMBER
            } else {
                Color32::from_rgb(0x55, 0x55, 0x55)
            },
        );
    }
    let rad_ang = angle_deg.to_radians();
    let tip = c + Vec2::new(rad_ang.cos(), rad_ang.sin()) * (rad - 6.0);
    painter.line_segment([c, tip], Stroke::new(2.5_f32, LED_GREEN_ON));
    painter.circle_filled(c, 3.2, Color32::WHITE);
}

/// Classic red APEM DIP switch package (`ON` header, `1..4` numbers, recessed slots, 3D white sliders, gold legs).
fn draw_apem_dip_switch(ui: &mut egui::Ui, switches: &mut [bool; 4]) {
    let w = ui.available_width().clamp(96.0, 146.0);
    let total_h = 54.0_f32;
    let (outer, _) = ui.allocate_exact_size(Vec2::new(w, total_h), Sense::hover());

    // Gold DIP pins peeking below the red body
    let body = Rect::from_min_max(outer.min, egui::pos2(outer.right(), outer.bottom() - 5.0));
    let slot_area_l = body.left() + 8.0;
    let slot_area_r = body.right() - 8.0;
    let col_w = (slot_area_r - slot_area_l) / 4.0;

    let p = ui.painter();
    let gold = Color32::from_rgb(0xD6, 0xAF, 0x3A);
    for i in 0..4 {
        let cx = slot_area_l + (i as f32 + 0.5) * col_w;
        p.line_segment(
            [egui::pos2(cx, body.bottom()), egui::pos2(cx, outer.bottom())],
            Stroke::new(2.2_f32, gold),
        );
    }

    // 3D Molded Red APEM Casing
    let red_main = Color32::from_rgb(0xC9, 0x24, 0x2A);
    let red_hi = Color32::from_rgb(0xEA, 0x5A, 0x5E);
    let red_lip = Color32::from_rgb(0x88, 0x13, 0x17);
    p.rect_filled(body, 2.0, red_main);
    let lip = Rect::from_min_max(egui::pos2(body.left(), body.bottom() - 3.5), body.max);
    p.rect_filled(lip, 1.0, red_lip);
    p.rect_stroke(body, 2.0, Stroke::new(1.0_f32, red_hi), StrokeKind::Inside);

    // "ON" and "APEM" molded white legends
    let legend_col = Color32::from_rgb(0xF5, 0xEA, 0xEA);
    p.text(
        egui::pos2(body.left() + 6.0, body.top() + 7.0),
        egui::Align2::LEFT_CENTER,
        "ON",
        FontId::monospace(8.5),
        legend_col,
    );
    p.text(
        egui::pos2(body.right() - 5.0, body.top() + 7.0),
        egui::Align2::RIGHT_CENTER,
        "APEM",
        FontId::monospace(7.5),
        Color32::from_rgb(0xEB, 0xD2, 0xD2),
    );

    // 4 Interactive Recessed Slots & Off-White Sliders
    let slot_top = body.top() + 14.0;
    let slot_bot = body.bottom() - 13.0;
    let slot_h = (slot_bot - slot_top).max(16.0);
    let slot_w = (col_w * 0.62).clamp(9.0, 16.0);

    for i in 0..4 {
        let on = switches[i];
        let cx = slot_area_l + (i as f32 + 0.5) * col_w;
        let slot_rect = Rect::from_center_size(
            egui::pos2(cx, (slot_top + slot_bot) * 0.5),
            Vec2::new(slot_w, slot_h),
        );

        // Hitbox covers slot + number label for effortless clicking
        let hit_rect = Rect::from_min_max(
            egui::pos2(cx - col_w * 0.45, body.top() + 10.0),
            egui::pos2(cx + col_w * 0.45, body.bottom()),
        );
        let resp = ui
            .interact(hit_rect, ui.id().with(("dip1_ch", i)), Sense::click())
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .on_hover_text(format!(
                "DIP1 Switch {} — {} (Click to toggle)",
                i + 1,
                if on { "ON (LOW)" } else { "OFF (HIGH)" }
            ));

        let p = ui.painter();
        // Dark recessed channel cavity
        p.rect_filled(slot_rect, 1.0, Color32::from_rgb(0x4E, 0x0B, 0x0E));
        p.rect_stroke(
            slot_rect,
            1.0,
            Stroke::new(1.0_f32, Color32::from_rgb(0x7E, 0x1A, 0x1F)),
            StrokeKind::Inside,
        );

        // 3D Off-White Actuator Knob (UP = ON, DOWN = OFF)
        let knob_h = (slot_h * 0.50).max(8.0);
        let ky = if on {
            slot_rect.top() + 1.0
        } else {
            slot_rect.bottom() - knob_h - 1.0
        };
        let knob = Rect::from_min_size(
            egui::pos2(slot_rect.left() + 1.5, ky),
            Vec2::new(slot_rect.width() - 3.0, knob_h),
        );
        p.rect_filled(knob, 1.0, Color32::from_rgb(0xEF, 0xEF, 0xEE));
        // Shaded bottom 3D thickness on white rocker
        let shade = Rect::from_min_max(egui::pos2(knob.left(), knob.bottom() - 2.5), knob.max);
        p.rect_filled(shade, 0.0, Color32::from_rgb(0xB4, 0xB9, 0xC0));
        // Highlight top edge
        p.line_segment(
            [knob.left_top(), knob.right_top()],
            Stroke::new(1.0_f32, Color32::WHITE),
        );

        // Channel number "1..4" at bottom of red casing
        p.text(
            egui::pos2(cx, body.bottom() - 7.5),
            egui::Align2::CENTER_CENTER,
            format!("{}", i + 1),
            FontId::monospace(8.5),
            legend_col,
        );

        if resp.clicked() {
            switches[i] = !switches[i];
        }
    }
}
