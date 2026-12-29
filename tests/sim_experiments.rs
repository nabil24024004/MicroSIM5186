use eframe::egui;
use micosim5186::app::{DocsTab, InspectorTab, MicoSimApp};
use micosim5186::manuals::homework::{verify_homework, HomeworkId};
use micosim5186::manuals::tutor::{
    mda8051_exp01_walkthrough, mda8086_manual_walkthrough, GuidedTutor, TutorTarget,
};
use micosim5186::manuals::{all_experiments, build_initial_pdf_library};
use micosim5186::pdf::render_pdf_bytes_sync;
use micosim5186::sim::cpu8051::kit::{Key8051, Mda8051Kit};
use micosim5186::sim::cpu8086::kit::{Key8086, Mda8086Kit};
use micosim5186::sim::{ChipKind, KitMode, RunState};

#[test]
fn test_8051_exp01_manual_keypad_machine_code() {
    let mut kit = Mda8051Kit::default();
    kit.power_on = true;
    kit.cable_ja_jb = true;
    kit.mode = KitMode::Kit;

    // Exact sequence from AAUB Exp 01 Pages 8-9:
    // RES -> AD -> DA -> 7 4 + F 7 + F 5 + 9 0 + 0 2 + 8 0 + 2 8 -> RES -> AD -> GO
    let keys = [
        Key8051::Res,
        Key8051::Ad,
        Key8051::Da,
        Key8051::Hex(0x7),
        Key8051::Hex(0x4),
        Key8051::Plus,
        Key8051::Hex(0xF),
        Key8051::Hex(0x7),
        Key8051::Plus,
        Key8051::Hex(0xF),
        Key8051::Hex(0x5),
        Key8051::Plus,
        Key8051::Hex(0x9),
        Key8051::Hex(0x0),
        Key8051::Plus,
        Key8051::Hex(0x0),
        Key8051::Hex(0x2),
        Key8051::Plus,
        Key8051::Hex(0x8),
        Key8051::Hex(0x0),
        Key8051::Plus,
        Key8051::Hex(0x2),
        Key8051::Hex(0x8),
        Key8051::Res,
        Key8051::Ad,
        Key8051::Go,
    ];

    for k in keys {
        kit.press_key(k);
    }

    assert_eq!(
        &kit.cpu.xram[0x2000..=0x2006],
        &[0x74, 0xF7, 0xF5, 0x90, 0x02, 0x80, 0x28]
    );

    kit.tick(0.05);

    assert_eq!(kit.led_states(), [false, false, false, true], "LED 5 must be lit");
    assert_eq!(kit.lcd.line_string(0).trim_end(), "A=F7 B=00 PSW=01");
    assert_eq!(kit.lcd.line_string(1).trim_end(), "SP=50 DPTR=0000");
    assert_eq!(kit.run_state, RunState::MonitorWaiting);
}

#[test]
fn test_8051_exp02_dip_switch_mirrors_leds() {
    let exps = all_experiments();
    let exp2 = exps.iter().find(|e| e.id == "8051_exp02").unwrap();

    let mut kit = Mda8051Kit::default();
    kit.power_on = true;
    kit.cable_ja_jb = true;
    let res = kit.assemble_and_load(exp2.template_code);
    assert!(res.ok(), "Exp 02 assembly failed: {:?}", res.errors);
    kit.run_state = RunState::Running;

    for pattern in [
        [true, false, false, false],
        [true, false, true, false],
        [false, true, true, false],
        [true, true, true, true],
        [false, false, false, false],
    ] {
        kit.dip_switches = pattern;
        kit.tick(0.01);
        assert_eq!(kit.led_states(), pattern, "LEDs should mirror DIP1 {:?}", pattern);
    }
}

#[test]
fn test_8051_exp03_closed_loop_dc_motor_control() {
    let exps = all_experiments();
    let exp3 = exps.iter().find(|e| e.id == "8051_exp03").unwrap();

    let mut kit = Mda8051Kit::default();
    kit.power_on = true;
    kit.cable_jb_jc = true;
    kit.switch_p0_12v = true;
    kit.switch_p1_12v = true;
    kit.dc_motor.load_torque = 0.25;

    let res = kit.assemble_and_load(exp3.template_code);
    assert!(res.ok(), "Exp 03 assembly failed: {:?}", res.errors);
    kit.run_state = RunState::Running;

    // Simulate 16 seconds of closed-loop control
    for _ in 0..1600 {
        kit.tick(0.01);
    }

    assert!(
        matches!(kit.run_state, RunState::Running),
        "Exp 03 should keep running cleanly, got {:?}",
        kit.run_state
    );
    let line0 = kit.lcd.line_string(0);
    let line1 = kit.lcd.line_string(1);
    assert!(line0.contains("Set Now"), "LCD line 0 = '{}'", line0);
    assert!(line1.contains("040"), "LCD line 1 should show set speed 040: '{}'", line1);

    // Measured speed at end of line 2 should converge close to 40
    let now_str = line1[10..13].trim();
    let now_val: i32 = now_str.parse().unwrap_or(-1);
    assert!(
        (now_val - 40).abs() <= 3,
        "Expected closed-loop speed ~40, got {} (LCD='{}')",
        now_val,
        line1
    );

    // Apply a mechanical load disturbance and verify DA_BUF increases & speed recovers to ~40
    let da_before = kit.cpu.iram[0x42];
    kit.dc_motor.load_torque = 0.70;
    for _ in 0..3500 {
        kit.tick(0.01);
    }
    let da_after = kit.cpu.iram[0x42];
    assert!(
        da_after > da_before,
        "Expected DA_BUF to increase under higher load: before={}, after={}",
        da_before,
        da_after
    );
    let line1_after = kit.lcd.line_string(1);
    let now_after: i32 = line1_after[10..13].trim().parse().unwrap_or(-1);
    assert!(
        (now_after - 40).abs() <= 3,
        "Expected speed recovery to ~40 under load, got {} (LCD='{}')",
        now_after,
        line1_after
    );
}

#[test]
fn test_8086_exp02_and_exp03_official_programs() {
    let exps = all_experiments();

    // Exp 02: LED11 blinking via 8255-CS2 Port B (1BH)
    let exp2 = exps.iter().find(|e| e.id == "8086_exp02").unwrap();
    let mut kit2 = Mda8086Kit::default();
    let asm2 = kit2.assemble_and_load(exp2.template_code);
    assert!(asm2.ok(), "8086 Exp 02 assembly failed: {:?}", asm2.errors);
    kit2.run_state = RunState::Running;
    let mut saw_on = false;
    let mut saw_off = false;
    for _ in 0..250 {
        kit2.tick(0.01);
        let leds = kit2.led_states();
        if leds == [true, false, false, false] {
            saw_on = true;
        } else if leds == [false, false, false, false] {
            saw_off = true;
        }
    }
    assert!(saw_on && saw_off, "8086 Exp 02 must toggle LED11 ON and OFF");

    // Exp 03: 7-Segment FND1 via 8255-CS2 Port A (19H) including 010000000B typo warning
    let exp3 = exps.iter().find(|e| e.id == "8086_exp03").unwrap();
    let mut kit3 = Mda8086Kit::default();
    let asm3 = kit3.assemble_and_load(exp3.template_code);
    assert!(asm3.ok(), "8086 Exp 03 assembly failed: {:?}", asm3.errors);
    assert!(
        !asm3.warnings.is_empty(),
        "Expected informational warning for 9-digit binary literal '010000000B'"
    );
    kit3.run_state = RunState::Running;
    let mut saw_80 = false;
    let mut saw_f9 = false;
    for _ in 0..250 {
        kit3.tick(0.01);
        if kit3.fnd1.raw_ca == 0x80 {
            saw_80 = true;
        } else if kit3.fnd1.raw_ca == 0xF9 {
            saw_f9 = true;
        }
    }
    assert!(saw_80 && saw_f9, "8086 Exp 03 must toggle FND1 between 80H and F9H");
}

#[test]
fn test_all_12_builtin_templates_assemble_and_run_cleanly() {
    let exps = all_experiments();
    assert_eq!(exps.len(), 12);

    for exp in &exps {
        match exp.chip {
            ChipKind::Mda8051 => {
                let mut k = Mda8051Kit::default();
                k.cable_ja_jb = true;
                k.cable_jd_stepper = true;
                let res = k.assemble_and_load(exp.template_code);
                assert!(res.ok(), "Template {} failed: {:?}", exp.id, res.errors);
                k.run_state = RunState::Running;
                k.tick(0.1);
                assert!(!matches!(k.run_state, RunState::Fault(_)), "{} faulted", exp.id);
            }
            ChipKind::Mda8086 => {
                let mut k = Mda8086Kit::default();
                let res = k.assemble_and_load(exp.template_code);
                assert!(res.ok(), "Template {} failed: {:?}", exp.id, res.errors);
                k.run_state = RunState::Running;
                k.tick(0.1);
                assert!(!matches!(k.run_state, RunState::Fault(_)), "{} faulted", exp.id);
            }
        }
    }
}

#[test]
fn test_homework_verifiers_pass_and_reject() {
    let hw1_good = "
CODE SEGMENT
PPIC_C EQU 1FH
PPIB   EQU 1BH
ORG 1000H
    MOV AL, 80H
    OUT PPIC_C, AL
L1: MOV AL, 00001111B
    OUT PPIB, AL
    CALL DLY
    MOV AL, 00000000B
    OUT PPIB, AL
    CALL DLY
    JMP L1
DLY: MOV CX, 4000H
D1: LOOP D1
    RET
CODE ENDS
END";
    assert!(verify_homework(HomeworkId::Mda8086Exp02Hw1, hw1_good).passed);
    assert!(!verify_homework(HomeworkId::Mda8086Exp02Hw2, hw1_good).passed);

    let hw2_good = "
CODE SEGMENT
PPIC_C EQU 1FH
PPIB   EQU 1BH
ORG 1000H
    MOV AL, 80H
    OUT PPIC_C, AL
L1: MOV AL, 00000011B
    OUT PPIB, AL
    CALL DLY
    MOV AL, 00001100B
    OUT PPIB, AL
    CALL DLY
    JMP L1
DLY: MOV CX, 4000H
D1: LOOP D1
    RET
CODE ENDS
END";
    assert!(verify_homework(HomeworkId::Mda8086Exp02Hw2, hw2_good).passed);

    let hw3_good = "
CODE SEGMENT
PPIC_C EQU 1FH
PPIA   EQU 19H
ORG 1000H
    MOV AL, 80H
    OUT PPIC_C, AL
L1: MOV SI, OFFSET DIGITS
    MOV CX, 10
NEXT:
    MOV AL, [SI]
    OUT PPIA, AL
    PUSH CX
    MOV CX, 4000H
D1: LOOP D1
    POP CX
    INC SI
    LOOP NEXT
    JMP L1
DIGITS DB 0C0H, 0F9H, 0A4H, 0B0H, 99H, 92H, 82H, 0F8H, 80H, 90H
CODE ENDS
END";
    assert!(verify_homework(HomeworkId::Mda8086Exp03Hw1, hw3_good).passed);

    let hw51_good = "
LCD_CLR    EQU 9073H
LCD_STRING EQU 90FBH
ORG 0000H
    JMP START
ORG 0030H
START:
    MOV SP, #60H
    CALL LCD_CLR
    CALL LCD_STRING
    DB 'DC Motor Speed Control Test',0
IDLE: JMP IDLE
END";
    assert!(verify_homework(HomeworkId::Mda8051Exp03Hw1, hw51_good).passed);
    assert!(!verify_homework(HomeworkId::Mda8051Exp03Hw1, "ORG 0\nJMP $\nEND").passed);
}

#[test]
fn test_guided_tutor_walkthrough_and_pdf_rendering() {
    let mut kit = Mda8051Kit::default();
    kit.power_on = true;
    kit.cable_ja_jb = true;
    kit.mode = KitMode::Pc;

    let mut tutor = GuidedTutor::default();
    tutor.start("Exp 01", ChipKind::Mda8051, mda8051_exp01_walkthrough());

    while !tutor.completed {
        let step = tutor.current_step().unwrap().clone();
        match step.target {
            TutorTarget::Ensure8051KitMode => {
                kit.mode = KitMode::Kit;
                tutor.on_8051_kit_mode(true);
            }
            TutorTarget::Press8051(k) => {
                kit.press_key(k);
                tutor.on_8051_key(k);
            }
            _ => panic!("Unexpected target in 8051 walkthrough"),
        }
    }
    kit.tick(0.05);
    assert!(tutor.completed);
    assert_eq!(kit.led_states(), [false, false, false, true]);

    // Verify all 5 bundled PDFs render cleanly via Windows.Data.Pdf
    let exps = all_experiments();
    let docs = build_initial_pdf_library(&exps);
    assert_eq!(docs.len(), 5, "Should bundle 5 official AAUB lab PDFs");
    for doc in &docs {
        let rendered = render_pdf_bytes_sync(&doc.bytes, 0, 100)
            .unwrap_or_else(|e| panic!("PDF {} failed to render: {}", doc.id, e));
        assert!(rendered.page_count >= 1);
        assert!(rendered.width > 100 && rendered.height > 100);
        assert_eq!(
            rendered.rgba.len(),
            (rendered.width * rendered.height * 4) as usize
        );
    }
}

#[test]
fn test_8086_kit_mode_manual_coding_lcd_step_reg_and_go() {
    let mut kit = Mda8086Kit::default();
    assert_eq!(kit.lcd.line_string(0).trim_end(), "Serial monitor !");
    assert_eq!(kit.lcd.line_string(1).trim_end(), "WWW.MIDASENG.COM");

    kit.set_mode(KitMode::Kit);
    assert_eq!(kit.lcd.line_string(0).trim_end(), "MDA-8086 VER 9.1");
    assert_eq!(kit.lcd.line_string(1).trim_end(), "8086 > input ?");

    // Test segment entry with ':' (set CS=0100H, then back to 0000:1000H)
    for k in [
        Key8086::Colon,
        Key8086::Hex(0),
        Key8086::Hex(1),
        Key8086::Hex(0),
        Key8086::Hex(0),
    ] {
        kit.press_key(k);
    }
    assert_eq!(kit.edit_seg, 0x0100);
    assert!(kit.lcd.line_string(0).starts_with("0100_:1000"));

    // Reset back to 0000:1000 and run the full Guided Tutor manual opcode sequence:
    // B0 80 E6 1F B0 0F E6 1B F4
    let mut tutor = GuidedTutor::default();
    tutor.start("8086 Manual", ChipKind::Mda8086, mda8086_manual_walkthrough());
    while !tutor.completed {
        let step = tutor.current_step().unwrap().clone();
        match step.target {
            TutorTarget::Ensure8086KitMode => {
                kit.set_mode(KitMode::Kit);
                tutor.on_8086_kit_mode(true);
            }
            TutorTarget::Press8086(k) => {
                kit.press_key(k);
                tutor.on_8086_key(k);
            }
            _ => panic!("Unexpected target"),
        }
    }
    kit.tick(0.05);
    assert_eq!(kit.led_states(), [true, true, true, true], "All 4 LEDs must light");
    assert!(kit.lcd.line_string(0).contains("AX=000F"));

    // Test multi-step STP advances IP cleanly on every press (not stuck at 1000H!)
    kit.press_key(Key8086::Res);
    kit.press_key(Key8086::Stp); // executes MOV AL, 80H (2 bytes) -> IP=1002
    assert_eq!(kit.cpu.ip, 0x1002);
    assert_eq!(kit.cpu.ax & 0xFF, 0x80);
    kit.press_key(Key8086::Stp); // executes OUT 1FH, AL (2 bytes) -> IP=1004
    assert_eq!(kit.cpu.ip, 0x1004);
    kit.press_key(Key8086::Stp); // executes MOV AL, 0FH (2 bytes) -> IP=1006
    assert_eq!(kit.cpu.ip, 0x1006);
    assert_eq!(kit.cpu.ax & 0xFF, 0x0F);

    // Test REG inspect + edit (set BX=1234H via keypad)
    kit.press_key(Key8086::Reg); // AX
    assert!(kit.lcd.line_string(0).starts_with("REG AX"));
    kit.press_key(Key8086::Plus); // BX
    assert!(kit.lcd.line_string(0).starts_with("REG BX"));
    for k in [
        Key8086::Hex(0x1),
        Key8086::Hex(0x2),
        Key8086::Hex(0x3),
        Key8086::Hex(0x4),
    ] {
        kit.press_key(k);
    }
    assert_eq!(kit.cpu.bx, 0x1234);

    // Test MON soft-break pauses running infinite loop & shows registers on LCD
    kit.press_key(Key8086::Res);
    kit.press_key(Key8086::Mon);
    assert_eq!(kit.run_state, RunState::MonitorWaiting);
    assert!(kit.lcd.line_string(1).contains("IP="));
}

#[test]
fn test_8051_kit_mode_warm_reset_preserves_iram_and_stepping() {
    let mut kit = Mda8051Kit::default();
    kit.set_mode(KitMode::Kit);
    kit.cable_ja_jb = true;

    // Exp 01 Example 02: Modify Internal RAM 0030H=ABH, 0031H=CDH, then press RES
    for k in [
        Key8051::Res,
        Key8051::Ad,
        Key8051::Hex(0x0),
        Key8051::Hex(0x0),
        Key8051::Hex(0x3),
        Key8051::Hex(0x0),
        Key8051::Da,
        Key8051::Hex(0xA),
        Key8051::Hex(0xB),
        Key8051::Plus,
        Key8051::Hex(0xC),
        Key8051::Hex(0xD),
        Key8051::Res,
    ] {
        kit.press_key(k);
    }
    assert_eq!(kit.cpu.iram[0x30], 0xAB);
    assert_eq!(kit.cpu.iram[0x31], 0xCD);

    // Enter 74 F7 F5 90 02 80 28 at 2000H and single-step with STP repeatedly
    for k in [
        Key8051::Ad,
        Key8051::Da,
        Key8051::Hex(0x7),
        Key8051::Hex(0x4),
        Key8051::Plus,
        Key8051::Hex(0xF),
        Key8051::Hex(0x7),
        Key8051::Plus,
        Key8051::Hex(0xF),
        Key8051::Hex(0x5),
        Key8051::Plus,
        Key8051::Hex(0x9),
        Key8051::Hex(0x0),
        Key8051::Plus,
        Key8051::Hex(0x0),
        Key8051::Hex(0x2),
        Key8051::Plus,
        Key8051::Hex(0x8),
        Key8051::Hex(0x0),
        Key8051::Plus,
        Key8051::Hex(0x2),
        Key8051::Hex(0x8),
        Key8051::Res,
        Key8051::Ad,
    ] {
        kit.press_key(k);
    }

    kit.press_key(Key8051::Stp); // MOV A, #0F7H -> PC=2002
    assert_eq!(kit.cpu.pc, 0x2002);
    assert_eq!(kit.cpu.acc(), 0xF7);
    assert!(kit.lcd.line_string(0).starts_with("A=F7"));

    kit.press_key(Key8051::Stp); // MOV P1, A -> PC=2004, LED5 ON
    assert_eq!(kit.cpu.pc, 0x2004);
    assert_eq!(kit.led_states(), [false, false, false, true]);
}

#[test]
fn test_kit_mode_direct_go_after_data_entry_and_empty_guard() {
    // 1. Fresh untouched 8051 KIT mode: pressing GO or STP must show hint instead of faulting at 8000H
    let mut kit51 = Mda8051Kit::default();
    kit51.cable_ja_jb = true;
    kit51.set_mode(KitMode::Kit);
    kit51.press_key(Key8051::Go);
    kit51.tick(0.05);
    assert_eq!(kit51.run_state, RunState::MonitorWaiting);
    assert_eq!(kit51.lcd.line_string(0).trim_end(), "No code in RAM!");

    // Enter 74 F7 F5 90 02 80 28 at 2000H and press GO directly (without RES -> AD first)
    for k in [
        Key8051::Ad,
        Key8051::Da,
        Key8051::Hex(0x7),
        Key8051::Hex(0x4),
        Key8051::Plus,
        Key8051::Hex(0xF),
        Key8051::Hex(0x7),
        Key8051::Plus,
        Key8051::Hex(0xF),
        Key8051::Hex(0x5),
        Key8051::Plus,
        Key8051::Hex(0x9),
        Key8051::Hex(0x0),
        Key8051::Plus,
        Key8051::Hex(0x0),
        Key8051::Hex(0x2),
        Key8051::Plus,
        Key8051::Hex(0x8),
        Key8051::Hex(0x0),
        Key8051::Plus,
        Key8051::Hex(0x2),
        Key8051::Hex(0x8),
        Key8051::Go,
    ] {
        kit51.press_key(k);
    }
    assert_eq!(kit51.entry_addr, 0x2000);
    kit51.tick(0.05);
    assert_eq!(kit51.led_states(), [false, false, false, true], "LED 5 must light on direct GO");
    assert_eq!(kit51.lcd.line_string(0).trim_end(), "A=F7 B=00 PSW=01");

    // 2. Fresh untouched 8086 KIT mode: pressing GO or STP must show hint instead of opcode 00H fault
    let mut kit86 = Mda8086Kit::default();
    kit86.set_mode(KitMode::Kit);
    kit86.press_key(Key8086::Go);
    kit86.tick(0.05);
    assert_eq!(kit86.run_state, RunState::MonitorWaiting);
    assert_eq!(kit86.lcd.line_string(0).trim_end(), "No code in RAM!");

    // Enter B0 80 E6 1F B0 0F E6 1B F4 at 0000:1000 and press GO directly (without RES -> AD first)
    for k in [
        Key8086::Ad,
        Key8086::Hex(0x1),
        Key8086::Hex(0x0),
        Key8086::Hex(0x0),
        Key8086::Hex(0x0),
        Key8086::Da,
        Key8086::Hex(0xB),
        Key8086::Hex(0x0),
        Key8086::Plus,
        Key8086::Hex(0x8),
        Key8086::Hex(0x0),
        Key8086::Plus,
        Key8086::Hex(0xE),
        Key8086::Hex(0x6),
        Key8086::Plus,
        Key8086::Hex(0x1),
        Key8086::Hex(0xF),
        Key8086::Plus,
        Key8086::Hex(0xB),
        Key8086::Hex(0x0),
        Key8086::Plus,
        Key8086::Hex(0x0),
        Key8086::Hex(0xF),
        Key8086::Plus,
        Key8086::Hex(0xE),
        Key8086::Hex(0x6),
        Key8086::Plus,
        Key8086::Hex(0x1),
        Key8086::Hex(0xB),
        Key8086::Plus,
        Key8086::Hex(0xF),
        Key8086::Hex(0x4),
        Key8086::Go,
    ] {
        kit86.press_key(k);
    }
    assert_eq!(kit86.entry_seg, 0x0000);
    assert_eq!(kit86.entry_addr, 0x1000);
    kit86.tick(0.05);
    assert_eq!(kit86.led_states(), [true, true, true, true], "All 4 8086 LEDs must light on direct GO");
    assert!(kit86.lcd.line_string(0).contains("AX=000F"));
}

#[test]
fn test_auto_switch_kit_to_pc_on_code_run() {
    let mut kit86 = Mda8086Kit::default();
    kit86.set_mode(KitMode::Kit);
    assert_eq!(kit86.mode, KitMode::Kit);
    kit86.exec_terminal_cmd("G");
    assert_eq!(kit86.mode, KitMode::Pc);
    assert!(kit86.run_state.is_running());

    let mut kit51 = Mda8051Kit::default();
    kit51.set_mode(KitMode::Kit);
    assert_eq!(kit51.mode, KitMode::Kit);
    kit51.exec_terminal_cmd("G");
    assert_eq!(kit51.mode, KitMode::Pc);
    assert!(kit51.run_state.is_running());

    let mut app = MicoSimApp::default();
    assert!(!app.bottom_panel_open, "Bottom drawer should start collapsed on first launch");
    app.active_chip = ChipKind::Mda8086;
    app.kit86.set_mode(KitMode::Kit);
    assert_eq!(app.kit86.mode, KitMode::Kit);
}

#[test]
fn test_kit_mode_short_programs_without_explicit_halt_return_cleanly() {
    // 1. 8051 KIT mode: enter 74 02 (MOV A, #02H without JMP 8028H), press GO -> returns cleanly
    let mut kit51 = Mda8051Kit::default();
    kit51.set_mode(KitMode::Kit);
    for k in [
        Key8051::Ad,
        Key8051::Da,
        Key8051::Hex(0x7),
        Key8051::Hex(0x4),
        Key8051::Plus,
        Key8051::Hex(0x0),
        Key8051::Hex(0x2),
        Key8051::Go,
    ] {
        kit51.press_key(k);
    }
    kit51.tick(0.05);
    assert_eq!(kit51.run_state, RunState::MonitorWaiting);
    assert_eq!(kit51.cpu.acc(), 0x02);
    assert_eq!(kit51.cpu.pc, 0x2002);
    assert_eq!(kit51.lcd.line_string(0).trim_end(), "A=02 B=00 PSW=01");

    // 2. 8086 KIT mode: enter BB 03 00 (MOV BX, 0003H without F4 HLT), press GO -> returns cleanly
    let mut kit86 = Mda8086Kit::default();
    kit86.set_mode(KitMode::Kit);
    for k in [
        Key8086::Ad,
        Key8086::Hex(0x1),
        Key8086::Hex(0x0),
        Key8086::Hex(0x0),
        Key8086::Hex(0x0),
        Key8086::Da,
        Key8086::Hex(0xB),
        Key8086::Hex(0xB),
        Key8086::Plus,
        Key8086::Hex(0x0),
        Key8086::Hex(0x3),
        Key8086::Plus,
        Key8086::Hex(0x0),
        Key8086::Hex(0x0),
        Key8086::Go,
    ] {
        kit86.press_key(k);
    }
    kit86.tick(0.05);
    assert_eq!(kit86.run_state, RunState::MonitorWaiting);
    assert_eq!(kit86.cpu.bx, 0x0003);
    assert_eq!(kit86.cpu.ip, 0x1003);
    assert!(kit86.lcd.line_string(0).contains("BX=0003"));
}

#[test]
fn test_bottom_drawer_lab_guide_and_pdf_viewer_scroll() {
    let ctx = egui::Context::default();
    micosim5186::ui::theme::apply_retro_winide_style(&ctx);

    let mut app = MicoSimApp::default();
    // Lab Guide & PDF Viewer now live in the standalone Docs window
    app.docs_window_open = true;
    app.docs_tab = DocsTab::LabGuide;
    // Hardware Inspector (Registers / Memory / 8255A PPI) stays below the workspace
    app.bottom_panel_open = true;
    app.inspector_tab = InspectorTab::Registers;

    let screen = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(1380.0, 840.0));

    // 1. Render Lab Guide inside the standalone Docs window and wheel-scroll it
    for (idx, evs) in [
        vec![],
        vec![egui::Event::PointerMoved(egui::pos2(520.0, 420.0))],
        vec![
            egui::Event::PointerMoved(egui::pos2(520.0, 420.0)),
            egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: egui::vec2(0.0, -240.0),
                modifiers: egui::Modifiers::NONE,
            },
        ],
        vec![],
        vec![],
    ]
    .into_iter()
    .enumerate()
    {
        let raw = egui::RawInput {
            screen_rect: Some(screen),
            time: Some((idx as f64) * 0.05),
            events: evs,
            ..Default::default()
        };
        let _ = ctx.run(raw, |ctx| app.render_frame(ctx));
    }

    let guide_id: egui::Id = ctx
        .data(|d| d.get_temp(egui::Id::new("micosim_last_guide_scroll_id")))
        .expect("guide_scroll ID should be recorded");
    let guide_state = egui::scroll_area::State::load(&ctx, guide_id)
        .expect("guide_scroll State should be persisted");
    assert!(
        guide_state.offset.y > 10.0,
        "Lab Guide must scroll down when wheel-scrolled, got offset.y = {}",
        guide_state.offset.y
    );

    // 2. Switch Docs window to PDF Viewer with a tall synthetic page texture and verify scrolling down
    app.docs_tab = DocsTab::PdfViewer;
    let doc_id = app.pdf_docs[0].id.clone();
    let tex = ctx.load_texture(
        "test_pdf_tex",
        egui::ColorImage::new([800, 1100], egui::Color32::WHITE),
        egui::TextureOptions::LINEAR,
    );
    app.pdf_state.textures.insert((doc_id, 0, 100), tex);

    for (idx, evs) in [
        vec![],
        vec![egui::Event::PointerMoved(egui::pos2(520.0, 420.0))],
        vec![
            egui::Event::PointerMoved(egui::pos2(520.0, 420.0)),
            egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: egui::vec2(0.0, -240.0),
                modifiers: egui::Modifiers::NONE,
            },
        ],
        vec![],
        vec![],
    ]
    .into_iter()
    .enumerate()
    {
        let raw = egui::RawInput {
            screen_rect: Some(screen),
            time: Some(1.0 + (idx as f64) * 0.05),
            events: evs,
            ..Default::default()
        };
        let _ = ctx.run(raw, |ctx| app.render_frame(ctx));
    }

    let pdf_id: egui::Id = ctx
        .data(|d| d.get_temp(egui::Id::new("micosim_last_pdf_scroll_id")))
        .expect("pdf_page_scroll ID should be recorded");
    let pdf_state = egui::scroll_area::State::load(&ctx, pdf_id)
        .expect("pdf_page_scroll State should be persisted");
    assert!(
        pdf_state.offset.y > 10.0,
        "PDF Viewer must scroll down when wheel-scrolled, got offset.y = {}",
        pdf_state.offset.y
    );
}
