use crate::sim::cpu8051::kit::Mda8051Kit;
use crate::sim::cpu8086::kit::Mda8086Kit;
use crate::sim::RunState;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HomeworkId {
    Mda8086Exp02Hw1,
    Mda8086Exp02Hw2,
    Mda8086Exp03Hw1,
    Mda8051Exp03Hw1,
}

impl HomeworkId {
    pub fn title(self) -> &'static str {
        match self {
            HomeworkId::Mda8086Exp02Hw1 => {
                "8086 Exp 02 HW #1: All 4 LEDs turn ON together, delay, then all turn OFF"
            }
            HomeworkId::Mda8086Exp02Hw2 => {
                "8086 Exp 02 HW #2: LEDs 1&2 ON while 3&4 OFF, then alternate"
            }
            HomeworkId::Mda8086Exp03Hw1 => {
                "8086 Exp 03 HW #1: Display digits 0 to 9 sequentially on 7-Segment (FND1)"
            }
            HomeworkId::Mda8051Exp03Hw1 => {
                "8051 Exp 03 HW #1: Display custom LCD startup message 'DC Motor Speed Control Test'"
            }
        }
    }
}

#[derive(Debug, Clone)]
pub struct HomeworkResult {
    pub passed: bool,
    pub summary: String,
}

/// Canonical Common-Anode patterns for digits 0..=9 (ignoring dp bit 7).
fn seven_seg_ca_digit(raw: u8) -> Option<u8> {
    match raw & 0x7F {
        0x40 => Some(0),
        0x79 => Some(1),
        0x24 => Some(2),
        0x30 => Some(3),
        0x19 => Some(4),
        0x12 => Some(5),
        0x02 | 0x03 => Some(6),
        0x78 | 0x58 => Some(7),
        0x00 => Some(8),
        0x10 | 0x18 => Some(9),
        _ => None,
    }
}

pub fn verify_homework(id: HomeworkId, source: &str) -> HomeworkResult {
    match id {
        HomeworkId::Mda8086Exp02Hw1 | HomeworkId::Mda8086Exp02Hw2 | HomeworkId::Mda8086Exp03Hw1 => {
            let mut kit = Mda8086Kit::default();
            kit.power_on = true;
            kit.cable_p3_led_7seg = true;
            let asm = kit.assemble_and_load(source);
            if !asm.ok() {
                return HomeworkResult {
                    passed: false,
                    summary: format!(
                        "Assembly error on line {}: {}",
                        asm.errors[0].line, asm.errors[0].message
                    ),
                };
            }
            kit.run_state = RunState::Running;
            let mut port_b_history = Vec::new();
            let mut port_a_digits = Vec::new();
            let mut last_b = None;
            let mut last_a = None;

            // Sample up to 6.0 simulated seconds in 10ms steps
            for _ in 0..600 {
                kit.tick(0.01);
                if matches!(kit.run_state, RunState::Fault(_)) {
                    return HomeworkResult {
                        passed: false,
                        summary: format!("CPU Fault during simulation: {}", kit.run_state.label()),
                    };
                }
                if !kit.ppi_cs2.port_b_is_input() {
                    let b = kit.ppi_cs2.effective_b() & 0x0F;
                    if last_b != Some(b) {
                        port_b_history.push(b);
                        last_b = Some(b);
                    }
                }
                if !kit.ppi_cs2.port_a_is_input() {
                    let a = kit.ppi_cs2.effective_a();
                    if last_a != Some(a) {
                        if let Some(d) = seven_seg_ca_digit(a) {
                            if port_a_digits.last() != Some(&d) {
                                port_a_digits.push(d);
                            }
                        }
                        last_a = Some(a);
                    }
                }
            }

            match id {
                HomeworkId::Mda8086Exp02Hw1 => {
                    let has_all_on = port_b_history.contains(&0x0F);
                    let has_all_off = port_b_history.contains(&0x00);
                    let has_transition = port_b_history
                        .windows(2)
                        .any(|w| (w[0] == 0x0F && w[1] == 0x00) || (w[0] == 0x00 && w[1] == 0x0F));
                    if has_all_on && has_all_off && has_transition {
                        HomeworkResult {
                            passed: true,
                            summary: "PASS! Observed all 4 LEDs (LED11-LED14) toggling cleanly between 0x0F (ON) and 0x00 (OFF).".into(),
                        }
                    } else {
                        HomeworkResult {
                            passed: false,
                            summary: format!(
                                "FAIL: Expected Port B (1BH) transitions between 0x0F and 0x00. Observed states: {:02X?}",
                                port_b_history
                            ),
                        }
                    }
                }
                HomeworkId::Mda8086Exp02Hw2 => {
                    let has_12 = port_b_history.contains(&0x03);
                    let has_34 = port_b_history.contains(&0x0C);
                    let has_alt = port_b_history
                        .windows(2)
                        .any(|w| (w[0] == 0x03 && w[1] == 0x0C) || (w[0] == 0x0C && w[1] == 0x03));
                    if has_12 && has_34 && has_alt {
                        HomeworkResult {
                            passed: true,
                            summary: "PASS! Observed LEDs 1&2 (0x03) alternating directly with LEDs 3&4 (0x0C).".into(),
                        }
                    } else {
                        HomeworkResult {
                            passed: false,
                            summary: format!(
                                "FAIL: Expected Port B (1BH) alternating between 0x03 and 0x0C. Observed states: {:02X?}",
                                port_b_history
                            ),
                        }
                    }
                }
                HomeworkId::Mda8086Exp03Hw1 => {
                    // Check if 0..=9 subsequence occurred in order
                    let mut next_expected = 0u8;
                    for &d in &port_a_digits {
                        if d == next_expected {
                            next_expected += 1;
                            if next_expected == 10 {
                                break;
                            }
                        }
                    }
                    if next_expected == 10 {
                        HomeworkResult {
                            passed: true,
                            summary: "PASS! Verified digits 0 -> 1 -> 2 -> 3 -> 4 -> 5 -> 6 -> 7 -> 8 -> 9 on FND1 (Port A = 19H)!".into(),
                        }
                    } else {
                        HomeworkResult {
                            passed: false,
                            summary: format!(
                                "FAIL: Expected sequence 0..9 on FND1 (19H), reached {}. Decoded digits seen: {:?}",
                                next_expected, port_a_digits
                            ),
                        }
                    }
                }
                _ => unreachable!(),
            }
        }
        HomeworkId::Mda8051Exp03Hw1 => {
            let mut kit = Mda8051Kit::default();
            kit.power_on = true;
            kit.cable_jb_jc = true;
            kit.switch_p0_12v = true;
            kit.switch_p1_12v = true;
            let asm = kit.assemble_and_load(source);
            if !asm.ok() {
                return HomeworkResult {
                    passed: false,
                    summary: format!(
                        "Assembly error on line {}: {}",
                        asm.errors[0].line, asm.errors[0].message
                    ),
                };
            }
            kit.lcd.char_history.clear();
            kit.run_state = RunState::Running;
            for _ in 0..40 {
                kit.tick(0.01);
            }
            let norm: String = kit
                .lcd
                .char_history
                .to_ascii_lowercase()
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ");
            if norm.contains("dc motor speed control test") {
                HomeworkResult {
                    passed: true,
                    summary: "PASS! Detected welcome message 'DC Motor Speed Control Test' written to LCD on startup.".into(),
                }
            } else {
                HomeworkResult {
                    passed: false,
                    summary: format!(
                        "FAIL: Expected 'DC Motor Speed Control Test' on LCD startup. LCD received: '{}'",
                        kit.lcd.char_history.trim()
                    ),
                }
            }
        }
    }
}
