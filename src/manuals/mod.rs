pub mod homework;
pub mod pdf_gen;
pub mod tutor;

use std::path::PathBuf;
use std::sync::Arc;

use crate::manuals::homework::HomeworkId;
use crate::manuals::tutor::{mda8051_exp01_walkthrough, mda8086_manual_walkthrough, TutorStep};
use crate::sim::ChipKind;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AutoWirePreset {
    None,
    Mda8051Exp01,
    Mda8051Exp02DipLed,
    Mda8051Exp03DcMotor,
    Mda8051DotMatrix,
    Mda8051Stepper,
    Mda8051AdcSpeaker,
    Mda8086ManualKit,
    Mda8086PortBAndFnd,
    Mda8086DotAndAdc,
}

#[derive(Debug, Clone)]
pub struct Experiment {
    pub id: &'static str,
    pub chip: ChipKind,
    pub number: &'static str,
    pub title: &'static str,
    pub is_official_pdf: bool,
    pub objectives: Vec<&'static str>,
    pub theory_sections: Vec<&'static str>,
    pub wiring_guide: Vec<(String, String)>,
    pub procedure_steps: Vec<&'static str>,
    pub template_code: &'static str,
    pub homework_prompts: Vec<&'static str>,
    pub auto_wire: AutoWirePreset,
    pub tutor_steps: Option<Vec<TutorStep>>,
    pub homework_checks: Vec<HomeworkId>,
}

#[derive(Debug, Clone)]
pub struct PdfDocumentEntry {
    pub id: String,
    pub title: String,
    pub chip: Option<ChipKind>,
    pub bytes: Arc<Vec<u8>>,
    pub source_path: Option<PathBuf>,
    pub is_bundled: bool,
}

pub fn all_experiments() -> Vec<Experiment> {
    vec![
        // ================= MDA-8051 SECTION =================
        Experiment {
            id: "8051_exp01",
            chip: ChipKind::Mda8051,
            number: "Experiment No. 01",
            title: "Familiarization with MDA-8051 & Loading Machine Codes",
            is_official_pdf: true,
            objectives: vec![
                "To familiarize with MDA-8051 (MDA-WinEMS51 VER 6.1) system configuration.",
                "To operate MDA-8051 in 'Machine Code' mode via physical keypad.",
                "To know about different registers inside 8051 microcontroller (A, B, PSW, SP, DPTR).",
            ],
            theory_sections: vec![
                "MDA-WinEMS51 uses an 8051/8031/8751 CPU clocked at 11.0592 MHz, 64KB Monitor ROM (8000H-BFFFH), 16x2 LCD display, 24-key hex/function keypad, 8255A PPI, 8x8 Dot Matrix, DAC0800, ADC0804, Stepper Motor, DC Motor, and Speaker.",
                "In Machine Code Mode (Jumper P1 = KIT), students press RES ('8051 > input ?'), AD (enter memory address), DA (edit memory byte), '+'/'-' (step address), GO (execute program), and STP (single-step).",
                "Jumping to Monitor ROM return address 8028H halts user code and updates the LCD with A, B, PSW, SP, and DPTR register contents. Writing 0F7H (11110111B) to P1 pulls P1.3 LOW, lighting LED 5.",
            ],
            wiring_guide: vec![
                ("Jumper P1".into(), "KIT (Machine Code Mode) for manual keypad, or PC for IDE load".into()),
                ("0000H ~ 6FFFH".into(), "SRAM (Program / Data memory)".into()),
                ("8000H ~ BFFFH".into(), "Monitor ROM (8028H return, 9073H..90FBH LCD routines)".into()),
                ("C008H ~ C00BH".into(), "8255A PPI (LCD & 89C51 Writer)".into()),
                ("C014H ~ C017H".into(), "8255A PPI (8x8 Dot Matrix LED)".into()),
                ("C018H / C010H".into(), "ADC0804 / Speaker Port".into()),
            ],
            procedure_steps: vec![
                "Move Jumper P1 to KIT (or click 'Auto-Wire for Experiment' / 'Start Guided Keypad Tutor').",
                "Press RES -> LCD displays '8051 > input ?'.",
                "Press AD -> LCD displays 'Addr. 2000_  Data FF'.",
                "Press DA -> cursor moves to Data field.",
                "Enter bytes: 74, +, F7, +, F5, +, 90, +, 02, +, 80, +, 28.",
                "Press RES -> AD -> GO. LED 5 lights up and LCD displays A=F7 B=00 PSW=01 / SP=50 DPTR=0000.",
            ],
            template_code: "; MDA-8051 Experiment No. 01 (Official AAUB Manual)\n; Lights LED 5 (P1.3 = 0) and returns to Monitor ROM (8028H)\n\n        ORG 2000H\n        MOV A,#0F7H       ; 74 F7 -> bit 3 low = LED 5 ON\n        MOV P1,A          ; F5 90 -> output to Port 1\n        JMP 8028H         ; 02 80 28 -> monitor return (displays registers)\n        END\n",
            homework_prompts: vec![
                "Practice Examples 01-03 from the manual: inspect internal RAM 0000H-0003H, modify 0030H-0031H to ABH/CDH, and edit external RAM 2000H.",
                "Use the Guided Keypad Tutor to manually key in 74 F7 F5 90 02 80 28 at 2000H without assembling!",
            ],
            auto_wire: AutoWirePreset::Mda8051Exp01,
            tutor_steps: Some(mda8051_exp01_walkthrough()),
            homework_checks: vec![],
        },
        Experiment {
            id: "8051_exp02",
            chip: ChipKind::Mda8051,
            number: "Experiment No. 02",
            title: "Familiarization with DIP Switch & LED Control using DIP Switch",
            is_official_pdf: true,
            objectives: vec![
                "To familiarize with DIP switch (DIP1) in MDA-EMS51.",
                "To operate DIP switch and read input state into 8051 Port 1.",
                "To understand SWAP, ORL, and PSW instructions.",
            ],
            theory_sections: vec![
                "SWAP A exchanges the upper nibble (bits 7..4) and lower nibble (bits 3..0) of the Accumulator.",
                "ORL performs a bitwise logical OR. Here ORL A,#0F0H keeps bits P1.7..P1.4 HIGH (configured as quasi-bidirectional input pins with pull-ups) while passing the lower nibble directly to LED2..LED5.",
                "PDF Typo Note: Page 3 of the manual prints 'ORL: A, #0F0H' with a stray colon after ORL. Clean ASM51 syntax is 'ORL A, #0F0H'.",
            ],
            wiring_guide: vec![
                ("Cable JA <-> JB".into(), "CONNECTED (routes P1.4..P1.7 to DIP1 and P1.0..P1.3 to LED2..LED5)".into()),
                ("DIP1 (1..4)".into(), "Click the red DIP1 switches on the PCB to toggle LED2..LED5 live!".into()),
            ],
            procedure_steps: vec![
                "Ensure JA <-> JB ribbon cable is connected (click Auto-Wire).",
                "Click AL (Assemble & Load) then Run.",
                "Flip DIP1 switches 1..4 on the board and observe LED2..LED5 mirror them immediately.",
            ],
            template_code: "; MDA-8051 Experiment No. 02 (Official AAUB Manual)\n; Note: PDF Page 3 contains typo 'ORL: A, #0F0H' -> fixed to 'ORL A, #0F0H'\n\n        ORG 0000H\n        JMP START\n\n        ORG 0030H\nSTART:  MOV PSW, #0\nLOOP:   MOV A, P1        ; Read DIP switch nibble (P1.4..P1.7)\n        SWAP A           ; Move upper nibble -> lower nibble (P1.0..P1.3)\n        ORL A, #0F0H     ; Keep P1.4..P1.7 high for input sensing\n        MOV P1, A        ; Drive active-low LED2..LED5\n        JMP LOOP\n        END\n",
            homework_prompts: vec![
                "Try toggling individual DIP switches 1-4 while running and watch Register A & P1 in the live inspector.",
            ],
            auto_wire: AutoWirePreset::Mda8051Exp02DipLed,
            tutor_steps: None,
            homework_checks: vec![],
        },
        Experiment {
            id: "8051_exp03",
            chip: ChipKind::Mda8051,
            number: "Experiment No. 03",
            title: "Closed-Loop DC Motor Speed Control using DAC and 8051",
            is_official_pdf: true,
            objectives: vec![
                "To control the speed of a DC motor using DAC0800 interfaced with 8051 Port 1.",
                "To implement a closed-loop speed control system using optical photo-interrupter feedback.",
                "To compare actual speed with set speed (SET_BUF = 40) and adjust DA_BUF accordingly.",
                "To use Timer0 (counter) and Timer1 (interval timer) interrupts with 16x2 LCD readout.",
            ],
            theory_sections: vec![
                "Port 1 drives the 8-bit DAC0800 (DA_BUF bounded within 45H..FFH). The optical photo-interrupter sends slot pulses into Timer0 (Mode 2 counter on T0 / P3.4), overflowing every SLOT=14 counts to increment SPD_BUF.",
                "Timer1 (Mode 1 timer) increments TIME_BUF until 15 intervals (~1.07s), then CHK_SPEED compares measured SPD_BUF against SET_BUF=40 using CJNE and adjusts DA_BUF up or down to maintain constant RPM even when mechanical load changes!",
            ],
            wiring_guide: vec![
                ("Jumper JB <-> JC".into(), "CONNECTED (links 8051 P1 to DAC0800 + DC Motor + T0 encoder)".into()),
                ("Switches P0 & P1".into(), "+12V ON (powers DC motor driver TR12)".into()),
                ("Motor Load Slider".into(), "Drag Load Torque on the board to test closed-loop disturbance recovery!".into()),
            ],
            procedure_steps: vec![
                "Connect JB <-> JC cable and turn P0/P1 +12V switches ON (or click Auto-Wire).",
                "Click AL (Assemble & Load) then Run.",
                "Observe LCD showing ' Set Now' and '  040     xxx'. Watch 'Now' converge to 040!",
                "Increase Mechanical Load on the board: watch 'Now' dip briefly, then DA_BUF increases to restore speed back to 040!",
            ],
            template_code: "; MDA-8051 Experiment No. 03 (Official AAUB Manual)\n; Closed-Loop DC Motor Speed Control via DAC0800, Timer0/Timer1 ISRs & LCD\n\nSLOT      EQU 14\nSPD_BUF   EQU 40H\nSET_BUF   EQU 41H\nDA_BUF    EQU 42H\nTIME_BUF  EQU 43H\nORG_ADDR  EQU 0000H\n\nLCD_CLR     EQU 9073H\nLCD_STRING  EQU 90FBH       ; String display\nLCD_CH_OUT  EQU 90EAH       ; Character display\nLCD_LNXX    EQU 908DH       ; Function / cursor cmd\n\n        ORG ORG_ADDR\n        JMP START\n\n        ORG ORG_ADDR+0BH\n        JMP TIME_INT0       ; Timer0 interrupt service routine\n\n        ORG ORG_ADDR+1BH\n        JMP TIME_INT1       ; Timer1 interrupt service routine\n\n        ORG ORG_ADDR+30H\nLCD_HTOA:\n        PUSH DPL\n        PUSH DPH\n        ANL A,#0FH\n        ADD A,#(ASC_TBL1-LCD_HTOA1)\n        MOVC A,@A+PC\nLCD_HTOA1: CALL LCD_CH_OUT\n        POP DPH\n        POP DPL\n        RET\nASC_TBL1: DB '0123456789ABCDEF'\n\nDISPLAY_BCD:\n        PUSH PSW\n        MOV PSW,#00010000B  ; BANK 2\n        MOV R2,#0\n        CLR C\nBCD1:   SUBB A,#100\n        INC R2\n        JNC BCD1\n        DEC R2\n        ADD A,#100\n        PUSH ACC\n        MOV A,R2\n        CALL LCD_HTOA\n        POP ACC\n        MOV R2,#0\n        CLR C\nBCD2:   SUBB A,#10\n        INC R2\n        JNC BCD2\n        DEC R2\n        ADD A,#10\n        PUSH ACC\n        MOV A,R2\n        CALL LCD_HTOA\n        POP ACC\n        CALL LCD_HTOA\n        POP PSW\n        RET\n\nCHK_SPEED:\n        PUSH PSW\n        MOV PSW,#00010000B\n        CJNE A,SET_BUF,NOT_EQU\n        SJMP SET_DA\nNOT_EQU:\n        JC UP_SPEED\n        MOV A,DA_BUF\n        CLR C\n        SUBB A,#045H\n        JC SET_DA\n        DEC DA_BUF\n        SJMP SET_DA\nUP_SPEED:\n        MOV A,DA_BUF\n        CLR C\n        SUBB A,#0FFH\n        JNC SET_DA\n        INC DA_BUF\nSET_DA:\n        MOV P1,DA_BUF\n        POP PSW\n        RET\n\nSTART:  MOV SP,#60H\n        MOV PSW,#0\n\n        ; LCD Mesg Output\n        CALL LCD_CLR\n        MOV A,#00001100B\n        CALL LCD_LNXX\n\n        CALL LCD_STRING\n        DB ' Set Now',0\n\n        MOV A,SET_BUF\n        JNZ SKIP01\n        MOV SET_BUF,#40\nSKIP01:\n        MOV A,#0C0H+2\n        CALL LCD_LNXX\n        MOV A,SET_BUF\n        CALL DISPLAY_BCD\n\n        MOV DA_BUF,#80H\n        MOV P1,#0FFH\n        MOV R0,#0\n        DJNZ R0,$\n\n        MOV TMOD,#00010110B\n        MOV TH0,#0FFH-SLOT\n        MOV TL0,#0FFH-SLOT\n        SETB ET0\n\n        MOV TMOD,#00010110B\n        MOV TH1,#0\n        MOV TL1,#0\n        SETB ET1\n\n        MOV TIME_BUF,#0\n        MOV SPD_BUF,TIME_BUF\n\n        SETB EA             ; Enable INT\n        SETB TR0            ; Timer0 run\n        SETB TR1            ; Timer1 run\n        SETB T0\n        SETB T1\n\nMAIN:   MOV A,TIME_BUF\n        CJNE A,#15,MAIN\n\n        CLR A\n        MOV TIME_BUF,A\n        MOV R2,SPD_BUF\n        MOV SPD_BUF,A\n        MOV A,R2\n        CALL CHK_SPEED\n\n        MOV A,#0C0H+10\n        CALL LCD_LNXX\n        MOV A,R2\n        CALL DISPLAY_BCD\n        JMP MAIN\n\nTIME_INT0:\n        CLR EA\n        INC SPD_BUF\n        SETB EA\n        RETI\n\nTIME_INT1:\n        CLR EA\n        INC TIME_BUF\n        SETB EA\n        RETI\n\n        END\n",
            homework_prompts: vec![
                "Modify the given program so that the LCD displays a custom welcome message: 'DC Motor Speed Control Test' on startup (verify in the Homework tab!).",
            ],
            auto_wire: AutoWirePreset::Mda8051Exp03DcMotor,
            tutor_steps: None,
            homework_checks: vec![HomeworkId::Mda8051Exp03Hw1],
        },
        Experiment {
            id: "8051_bonus_dot",
            chip: ChipKind::Mda8051,
            number: "Bonus Exp 04",
            title: "8x8 Dot Matrix Pattern Display via 8255A (C014H-C017H)",
            is_official_pdf: false,
            objectives: vec![
                "To drive the 8x8 Dot Matrix LED display on MDA-8051 via 8255A PPI at C014H-C017H.",
                "To understand multiplexed row/column scanning with external XDATA memory mapping.",
            ],
            theory_sections: vec![
                "The second 8255A on MDA-EMS51 is mapped to XDATA addresses C014H (Port A), C015H (Port B), C016H (Port C), and C017H (Control). Writing 80H to C017H sets all ports to Mode 0 Output.",
            ],
            wiring_guide: vec![
                ("C014H (Port A)".into(), "Row pixel data (active high)".into()),
                ("C015H / C016H".into(), "Column scan mask (active low)".into()),
                ("C017H".into(), "8255A Control Register (80H)".into()),
            ],
            procedure_steps: vec![
                "Click AL (Assemble & Load) then Run.",
                "Observe the scrolling/lit 'A' symbol on the 8x8 Dot Matrix LED panel.",
            ],
            template_code: "; MDA-8051 Bonus 04: 8x8 Dot Matrix Display ('A' Pattern)\n        ORG 0000H\n        JMP START\n        ORG 0030H\nSTART:  MOV DPTR, #0C017H\n        MOV A, #80H         ; Mode 0 all outputs\n        MOVX @DPTR, A\nLOOP:   MOV R0, #0\n        MOV R1, #0FEH       ; Column 0 active low\nNEXT_C: MOV A, R0\n        MOV DPTR, #FONT_A\n        MOVC A, @A+DPTR\n        MOV DPTR, #0C014H   ; Row bits\n        MOVX @DPTR, A\n        MOV A, R1\n        MOV DPTR, #0C015H   ; Column select\n        MOVX @DPTR, A\n        MOV R2, #40\nDLY:    DJNZ R2, DLY\n        MOV A, R1\n        RL A\n        MOV R1, A\n        INC R0\n        CJNE R0, #8, NEXT_C\n        JMP LOOP\nFONT_A: DB 00H, 7EH, 88H, 88H, 88H, 7EH, 00H, 00H\n        END\n",
            homework_prompts: vec![
                "Edit FONT_A bytes to display your own custom letter or aviation emblem!",
            ],
            auto_wire: AutoWirePreset::Mda8051DotMatrix,
            tutor_steps: None,
            homework_checks: vec![],
        },
        Experiment {
            id: "8051_bonus_stepper",
            chip: ChipKind::Mda8051,
            number: "Bonus Exp 05",
            title: "Stepping Motor Rotation Control via Port 1 (JD)",
            is_official_pdf: false,
            objectives: vec![
                "To interface and rotate the 4-phase unipolar stepper motor on MDA-8051.",
            ],
            theory_sections: vec![
                "Energizing coils P1.0..P1.3 in sequence (09H -> 0CH -> 06H -> 03H) rotates the stepper motor continuously in one direction; reversing the table reverses rotation.",
            ],
            wiring_guide: vec![
                ("Connector JD".into(), "Stepper Motor Driver connected to lower P1".into()),
            ],
            procedure_steps: vec![
                "Click Auto-Wire, then AL (Load), then Run.",
                "Watch the Stepper Motor rotor and coil indicators rotate steadily!",
            ],
            template_code: "; MDA-8051 Bonus 05: 4-Phase Stepper Motor Rotation\n        ORG 0000H\n        JMP START\n        ORG 0030H\nSTART:  MOV R0, #0\nSTEP:   MOV A, R0\n        MOV DPTR, #SEQ\n        MOVC A, @A+DPTR\n        MOV P1, A\n        MOV R1, #200\nD1:     MOV R2, #250\nD2:     DJNZ R2, D2\n        DJNZ R1, D1\n        INC R0\n        ANL 00H, #03H\n        JMP STEP\nSEQ:    DB 09H, 0CH, 06H, 03H\n        END\n",
            homework_prompts: vec![
                "Reverse the SEQ table order (03H, 06H, 0CH, 09H) to reverse rotation direction.",
            ],
            auto_wire: AutoWirePreset::Mda8051Stepper,
            tutor_steps: None,
            homework_checks: vec![],
        },
        Experiment {
            id: "8051_bonus_adc_spk",
            chip: ChipKind::Mda8051,
            number: "Bonus Exp 06",
            title: "ADC0804 Analog Voltage Readout & Speaker Tone Synthesizer",
            is_official_pdf: false,
            objectives: vec![
                "To sample analog voltage from ADC0804 (C018H) and display its hex value on LCD.",
                "To generate an audible square-wave tone on the on-board Speaker (C010H).",
            ],
            theory_sections: vec![
                "Writing to C018H starts ADC0804 conversion; reading C018H returns the 8-bit sample (00H..FFH for 0..5V). Writing repeatedly to C010H toggles the speaker driver.",
            ],
            wiring_guide: vec![
                ("C018H".into(), "ADC0804 Start Conversion & Data Read".into()),
                ("C010H".into(), "Speaker Pulse Toggle".into()),
                ("ADC Knob".into(), "Drag the 0.0V - 5.0V Analog Input slider on the PCB!".into()),
            ],
            procedure_steps: vec![
                "Click AL (Load) then Run. Adjust the ADC0804 Voltage knob!",
                "Unmute Speaker Audio in the toolbar to hear pitch vary with ADC voltage.",
            ],
            template_code: "; MDA-8051 Bonus 06: ADC0804 Voltage Read + Speaker Tone\nLCD_CLR    EQU 9073H\nLCD_LNXX   EQU 908DH\nLCD_CH_OUT EQU 90EAH\nLCD_STRING EQU 90FBH\n\n        ORG 0000H\n        JMP START\n        ORG 0030H\nSTART:  MOV SP, #60H\n        CALL LCD_CLR\n        CALL LCD_STRING\n        DB 'ADC0804=',0\nLOOP:   MOV DPTR, #0C018H\n        MOVX @DPTR, A        ; Start conversion\n        MOVX A, @DPTR        ; Read 8-bit ADC sample\n        MOV R4, A\n        MOV A, #89H\n        CALL LCD_LNXX\n        MOV A, R4\n        SWAP A\n        CALL HTOA\n        MOV A, R4\n        CALL HTOA\n        ; Toggle speaker at rate proportional to ADC\n        MOV DPTR, #0C010H\n        MOVX @DPTR, A\n        MOV A, R4\n        ADD A, #20\n        MOV R5, A\nTONE:   DJNZ R5, TONE\n        JMP LOOP\nHTOA:   ANL A, #0FH\n        ADD A, #(TBL-HTOA1)\n        MOVC A, @A+PC\nHTOA1:  JMP LCD_CH_OUT\nTBL:    DB '0123456789ABCDEF'\n        END\n",
            homework_prompts: vec![],
            auto_wire: AutoWirePreset::Mda8051AdcSpeaker,
            tutor_steps: None,
            homework_checks: vec![],
        },

        // ================= MDA-8086 SECTION =================
        Experiment {
            id: "8086_exp01",
            chip: ChipKind::Mda8086,
            number: "Bonus Exp 01",
            title: "MDA-8086 Familiarization & Manual Machine Code Entry",
            is_official_pdf: false,
            objectives: vec![
                "To familiarize with MDA-8086 architecture, 16-bit registers (AX-DX, CS:IP), and 6-digit monitor display.",
                "To practice both Terminal Mode (G, T, R, D, E) and Manual Keypad Machine Code entry (KIT mode).",
            ],
            theory_sections: vec![
                "MDA-8086 runs an Intel 8086 CPU with 1MB address space and dual 8255A PPIs (CS1 at 18H-1EH, CS2 at 19H-1FH).",
                "Students can either write 8086 assembly and press AL + G in the Serial Terminal, or switch Mode to KIT and key in raw 8086 opcodes via the tactile keypad.",
            ],
            wiring_guide: vec![
                ("Mode Switch".into(), "KIT for manual 7-seg keypad entry; PC for WinIDE8086 Terminal".into()),
                ("8255A-CS2".into(), "19H (Port A = FND1), 1BH (Port B = LEDs), 1DH (Port C), 1FH (Control)".into()),
            ],
            procedure_steps: vec![
                "Try 'Start Guided Keypad Tutor' to enter B0 80 E6 1F B0 0F E6 1B F4 manually!",
                "Or switch to PC mode, click AL, and step through registers with T in the terminal.",
            ],
            template_code: "; MDA-8086 Bonus Exp 01: Register & LED Quick Test\nCODE SEGMENT\nASSUME CS:CODE,DS:CODE\nPPIC_C EQU 1FH\nPPIB   EQU 1BH\n\nORG 1000H\n    MOV AX, 1234H\n    MOV BX, 5678H\n    ADD AX, BX         ; AX = 68ACH\n    MOV AL, 10000000B\n    OUT PPIC_C, AL\n    MOV AL, 00001111B  ; Light all 4 LEDs\n    OUT PPIB, AL\n    HLT\nCODE ENDS\nEND\n",
            homework_prompts: vec![
                "Use the Terminal commands R, T, and D 1000 to inspect memory and flags step-by-step.",
            ],
            auto_wire: AutoWirePreset::Mda8086ManualKit,
            tutor_steps: Some(mda8086_manual_walkthrough()),
            homework_checks: vec![],
        },
        Experiment {
            id: "8086_exp02",
            chip: ChipKind::Mda8086,
            number: "Experiment No. 02",
            title: "Interfacing of LED with MDA-8086 Microprocessor",
            is_official_pdf: true,
            objectives: vec![
                "To interface LEDs (LED11-LED14) with 8086 microprocessor via 8255 PPI.",
                "Internal connection and Control Word configuration of 8255 PPI with 8086.",
            ],
            theory_sections: vec![
                "8255A-CS2 maps 19H (Port A), 1BH (Port B), 1DH (Port C), and 1FH (Control Register). LED11-LED14 connect to Port B (PB0..PB3) through 330-ohm resistors.",
                "Writing Control Word 10000000B (80H) to 1FH configures Mode 0 with Ports A, B, and C all as Outputs. Outputting 00000001B to 1BH turns LED11 ON; outputting 00000000B turns it OFF.",
            ],
            wiring_guide: vec![
                ("8255-CS2: 19H".into(), "Port A Data Register".into()),
                ("8255-CS2: 1BH".into(), "Port B Data Register (LED11..LED14)".into()),
                ("8255-CS2: 1DH".into(), "Port C Data Register".into()),
                ("8255-CS2: 1FH".into(), "Control Register (80H = Mode 0 All Output)".into()),
            ],
            procedure_steps: vec![
                "Turn on the 8086 microprocessor kit (Power ON, P3/P4 wired).",
                "Load the assembly program using AL (Assemble & Load).",
                "To execute, click Run or type G and press Enter in the Serial Terminal.",
                "Observe LED11 blinking steadily on the MDA-8086 PCB!",
            ],
            template_code: "; MDA-8086 Experiment No. 02 (Official AAUB Manual)\n; Blink LED11 via 8255A-CS2 Port B (1BH)\n\nCODE SEGMENT\nASSUME CS:CODE,DS:CODE,ES:CODE,SS:CODE\n;\nPPIC_C EQU 1FH\nPPIC   EQU 1DH\nPPIB   EQU 1BH\nPPIA   EQU 19H\n;\nORG 1000H\n    MOV AL,10000000B\n    OUT PPIC_C,AL\n;\nL1: MOV AL,00000001B\n    OUT PPIB,AL\n    CALL DELAY\n    MOV AL,00000000B\n    OUT PPIB,AL\n    CALL DELAY\n    JMP L1\nDELAY: MOV CX,1111111111111111B\nTIMER1: NOP\n    NOP\n    NOP\n    NOP\n    LOOP TIMER1\n    RET\n;\nCODE ENDS\nEND\n",
            homework_prompts: vec![
                "1. Create a new code where all the LEDs (LED11-LED14) will turn on at the same time and after a while all the LEDs will turn off.",
                "2. Create a code where LEDs one and two are on while LED three and LED four are off and after a while LED three and four are on while LED one and two are off.",
            ],
            auto_wire: AutoWirePreset::Mda8086PortBAndFnd,
            tutor_steps: None,
            homework_checks: vec![HomeworkId::Mda8086Exp02Hw1, HomeworkId::Mda8086Exp02Hw2],
        },
        Experiment {
            id: "8086_exp03",
            chip: ChipKind::Mda8086,
            number: "Experiment No. 03",
            title: "Interfacing of Seven Segment Display with MDA-8086 Microprocessor",
            is_official_pdf: true,
            objectives: vec![
                "To interface Common Anode 7-Segment Display (FND1) with 8086 microprocessor by 8255 PPI.",
                "To understand active-low Common Anode segment encoding (PA0=a .. PA6=g, PA7=dp).",
            ],
            theory_sections: vec![
                "In a Common Anode (CA) 7-segment display, all anodes connect to +5V (logic 1). Individual LED segments illuminate when driven LOW (logic 0) from 8255A-CS2 Port A (19H).",
                "For example, digit '1' (segments b, c ON) is 11111001B (F9H), and digit '0' (segments a..f ON, g/dp OFF) is 11000000B (C0H). Note: PDF Page 5 prints a 9-bit typo '010000000B' (80H) which our assembler handles with an informational warning.",
            ],
            wiring_guide: vec![
                ("8255-CS2: 19H".into(), "Port A -> FND1 Common Anode Segments (PA0=a..PA7=dp)".into()),
                ("8255-CS2: 1FH".into(), "Control Register (80H = Mode 0 All Output)".into()),
            ],
            procedure_steps: vec![
                "Ensure 8086 kit power and P3/P4 connector are ON.",
                "Assemble & Load (AL) the code, then type G in Terminal or press Run.",
                "Watch FND1 toggle cleanly between segments on Port A!",
            ],
            template_code: "; MDA-8086 Experiment No. 03 (Official AAUB Manual)\n; Drive Common Anode 7-Segment FND1 via 8255A-CS2 Port A (19H)\n\nCODE SEGMENT\nASSUME CS:CODE,DS:CODE,ES:CODE,SS:CODE\n;\nPPIC_C EQU 1FH\nPPIC   EQU 1DH\nPPIB   EQU 1BH\nPPIA   EQU 19H\n;\nORG 1000H\n    MOV AL,10000000B\n    OUT PPIC_C,AL\n    MOV AL,11111111B\n    OUT PPIA, AL\n;\nL1: MOV AL,010000000B   ; PDF literal (010000000B = 80H; use 11000000B for '0')\n    OUT PPIA,AL\n    CALL DELAY\n    MOV AL,11111001B    ; Digit '1' (b, c ON)\n    OUT PPIA,AL\n    CALL DELAY\n    JMP L1\nDELAY: MOV CX,1111111111111111B\nTIMER1: NOP\n    NOP\n    NOP\n    NOP\n    LOOP TIMER1\n    RET\n;\nCODE ENDS\nEND\n",
            homework_prompts: vec![
                "1. Create a new code that will display the digits 0 to 9 on the seven segment display (test it in the Homework tab!).",
            ],
            auto_wire: AutoWirePreset::Mda8086PortBAndFnd,
            tutor_steps: None,
            homework_checks: vec![HomeworkId::Mda8086Exp03Hw1],
        },
        Experiment {
            id: "8086_bonus_stepper",
            chip: ChipKind::Mda8086,
            number: "Bonus Exp 04",
            title: "Stepper Motor Interfacing via 8255A-CS2 Port C (1DH)",
            is_official_pdf: false,
            objectives: vec![
                "To drive the 4-phase stepping motor from 8086 via 8255A-CS2 Port C (1DH).",
            ],
            theory_sections: vec![
                "Port C lower pins (PC0..PC3) connect to the stepper motor driver transistors. Rotating 4-bit phase sequences drives clockwise or counter-clockwise steps.",
            ],
            wiring_guide: vec![
                ("8255-CS2: 1DH".into(), "Port C lower nibble -> Stepper Motor Driver".into()),
            ],
            procedure_steps: vec![
                "Click AL (Load) then Run and observe the Stepper Motor rotating.",
            ],
            template_code: "; MDA-8086 Bonus 04: Stepper Motor via 8255A-CS2 Port C (1DH)\nCODE SEGMENT\nASSUME CS:CODE,DS:CODE\nPPIC_C EQU 1FH\nPPIC   EQU 1DH\n\nORG 1000H\n    MOV AL, 10000000B\n    OUT PPIC_C, AL\n    MOV AL, 00010001B\nL1: OUT PPIC, AL\n    CALL DELAY\n    ROL AL, 1\n    JMP L1\nDELAY: MOV CX, 8000H\nDLY:   NOP\n       LOOP DLY\n       RET\nCODE ENDS\nEND\n",
            homework_prompts: vec!["Change ROL AL, 1 to ROR AL, 1 to reverse the motor!"],
            auto_wire: AutoWirePreset::Mda8086PortBAndFnd,
            tutor_steps: None,
            homework_checks: vec![],
        },
        Experiment {
            id: "8086_bonus_dot",
            chip: ChipKind::Mda8086,
            number: "Bonus Exp 05",
            title: "8x8 Dot Matrix Interfacing via 8255A-CS1 (18H-1EH)",
            is_official_pdf: false,
            objectives: vec![
                "To scan an 8x8 LED Dot Matrix pattern using 8255A-CS1 (18H, 1AH, 1EH).",
            ],
            theory_sections: vec![
                "8255A-CS1 controls the Dot Matrix and ADC interface. Port A (18H) outputs row pattern bits while Port B (1AH) selects the active-low column.",
            ],
            wiring_guide: vec![
                ("8255-CS1: 18H/1AH/1EH".into(), "Row / Column / Control for 8x8 Dot Matrix".into()),
            ],
            procedure_steps: vec![
                "Click AL (Load) then Run to display an '8' chevron pattern on the 8x8 Dot Matrix.",
            ],
            template_code: "; MDA-8086 Bonus 05: 8x8 Dot Matrix Display via 8255A-CS1\nCODE SEGMENT\nASSUME CS:CODE,DS:CODE\nCS1_PA  EQU 18H\nCS1_PB  EQU 1AH\nCS1_CTL EQU 1EH\n\nORG 1000H\n    MOV AL, 80H\n    OUT CS1_CTL, AL\nMAIN:\n    MOV SI, OFFSET PATTERN\n    MOV CX, 8\n    MOV BL, 11111110B\nNEXT:\n    MOV AL, [SI]\n    OUT CS1_PA, AL\n    MOV AL, BL\n    OUT CS1_PB, AL\n    PUSH CX\n    MOV CX, 400H\nD1: LOOP D1\n    POP CX\n    ROL BL, 1\n    INC SI\n    LOOP NEXT\n    JMP MAIN\nPATTERN DB 00H, 3CH, 42H, 42H, 3CH, 42H, 42H, 3CH\nCODE ENDS\nEND\n",
            homework_prompts: vec![],
            auto_wire: AutoWirePreset::Mda8086DotAndAdc,
            tutor_steps: None,
            homework_checks: vec![],
        },
        Experiment {
            id: "8086_bonus_adc_spk",
            chip: ChipKind::Mda8086,
            number: "Bonus Exp 06",
            title: "ADC0804 Level Meter on LEDs & Speaker Tone Generator",
            is_official_pdf: false,
            objectives: vec![
                "To read analog potentiometer voltage from ADC0804 and display high nibble on LED11-LED14.",
                "To generate tone pulses on the 8086 speaker port.",
            ],
            theory_sections: vec![
                "Reading port 20H samples the 8-bit ADC0804. Shifting right by 4 maps the 0..5V range directly onto the 4 indicator LEDs while toggling port 61H creates an audible tone.",
            ],
            wiring_guide: vec![
                ("Port 20H / 08H".into(), "ADC0804 Analog Sample Input".into()),
                ("Port 61H".into(), "Speaker Tone Driver".into()),
            ],
            procedure_steps: vec![
                "Click AL (Load) then Run. Adjust the ADC0804 Voltage knob on the PCB!",
            ],
            template_code: "; MDA-8086 Bonus 06: ADC0804 Level Meter + Speaker Tone\nCODE SEGMENT\nASSUME CS:CODE,DS:CODE\nPPIC_C EQU 1FH\nPPIB   EQU 1BH\n\nORG 1000H\n    MOV AL, 80H\n    OUT PPIC_C, AL\n    MOV BL, 0\nLOOP:\n    IN AL, 20H\n    MOV CL, 4\n    SHR AL, CL\n    OUT PPIB, AL\n    XOR BL, 1\n    MOV AL, BL\n    OUT 61H, AL\n    MOV CX, 300H\nD1: LOOP D1\n    JMP LOOP\nCODE ENDS\nEND\n",
            homework_prompts: vec![],
            auto_wire: AutoWirePreset::Mda8086DotAndAdc,
            tutor_steps: None,
            homework_checks: vec![],
        },
    ]
}

/// Build the initial list of PDF documents (5 bundled official PDFs + any PDFs in ./manuals/).
pub fn build_initial_pdf_library(experiments: &[Experiment]) -> Vec<PdfDocumentEntry> {
    let mut docs = Vec::new();
    for exp in experiments.iter().filter(|e| e.is_official_pdf) {
        let bytes = pdf_gen::generate_manual_pdf(exp);
        docs.push(PdfDocumentEntry {
            id: format!("bundled_{}", exp.id),
            title: format!("[Bundled] {} - {}", exp.chip.short_name(), exp.number),
            chip: Some(exp.chip),
            bytes: Arc::new(bytes),
            source_path: None,
            is_bundled: true,
        });
    }

    // Auto-discover any external .pdf files placed inside a `manuals/` folder next to the .exe (MSIX/portable) or cwd
    let mut search_dirs = Vec::new();
    let mut seen_canon = std::collections::HashSet::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let p = dir.join("manuals");
            let key = std::fs::canonicalize(&p).unwrap_or_else(|_| p.clone());
            if seen_canon.insert(key) {
                search_dirs.push(p);
            }
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        let p = cwd.join("manuals");
        let key = std::fs::canonicalize(&p).unwrap_or_else(|_| p.clone());
        if seen_canon.insert(key) {
            search_dirs.push(p);
        }
    }

    let mut seen_filenames = std::collections::HashSet::new();
    for dir in search_dirs {
        if let Ok(entries) = std::fs::read_dir(&dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path
                    .extension()
                    .and_then(|e| e.to_str())
                    .map(|e| e.eq_ignore_ascii_case("pdf"))
                    .unwrap_or(false)
                {
                    let fname = path
                        .file_name()
                        .and_then(|s| s.to_str())
                        .unwrap_or("External.pdf")
                        .to_string();
                    if !seen_filenames.insert(fname.to_ascii_lowercase()) {
                        continue;
                    }
                    if let Ok(bytes) = std::fs::read(&path) {
                        docs.push(PdfDocumentEntry {
                            id: format!("disk_{}", path.display()),
                            title: format!("[manuals/] {}", fname),
                            chip: None,
                            bytes: Arc::new(bytes),
                            source_path: Some(path),
                            is_bundled: false,
                        });
                    }
                }
            }
        }
    }

    docs
}
