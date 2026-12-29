use crate::sim::cpu8051::kit::Key8051;
use crate::sim::cpu8086::kit::Key8086;
use crate::sim::ChipKind;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TutorTarget {
    Ensure8051KitMode,
    Press8051(Key8051),
    Ensure8086KitMode,
    Press8086(Key8086),
}

#[derive(Debug, Clone)]
pub struct TutorStep {
    pub instruction: String,
    pub expected_display: String,
    pub target: TutorTarget,
}

#[derive(Debug, Clone)]
pub struct GuidedTutor {
    pub active: bool,
    pub title: String,
    pub chip: ChipKind,
    pub steps: Vec<TutorStep>,
    pub current_idx: usize,
    pub completed: bool,
}

impl Default for GuidedTutor {
    fn default() -> Self {
        Self {
            active: false,
            title: String::new(),
            chip: ChipKind::Mda8051,
            steps: Vec::new(),
            current_idx: 0,
            completed: false,
        }
    }
}

impl GuidedTutor {
    pub fn start(&mut self, title: &str, chip: ChipKind, steps: Vec<TutorStep>) {
        self.title = title.to_string();
        self.chip = chip;
        self.steps = steps;
        self.current_idx = 0;
        self.completed = self.steps.is_empty();
        self.active = !self.steps.is_empty();
    }

    pub fn stop(&mut self) {
        self.active = false;
        self.completed = false;
    }

    pub fn current_step(&self) -> Option<&TutorStep> {
        if self.active && !self.completed {
            self.steps.get(self.current_idx)
        } else {
            None
        }
    }

    pub fn target_key_8051(&self) -> Option<Key8051> {
        match self.current_step()?.target {
            TutorTarget::Press8051(k) => Some(k),
            _ => None,
        }
    }

    pub fn target_key_8086(&self) -> Option<Key8086> {
        match self.current_step()?.target {
            TutorTarget::Press8086(k) => Some(k),
            _ => None,
        }
    }

    pub fn needs_8051_kit_mode(&self) -> bool {
        matches!(
            self.current_step().map(|s| &s.target),
            Some(TutorTarget::Ensure8051KitMode)
        )
    }

    pub fn needs_8086_kit_mode(&self) -> bool {
        matches!(
            self.current_step().map(|s| &s.target),
            Some(TutorTarget::Ensure8086KitMode)
        )
    }

    pub fn on_8051_kit_mode(&mut self, is_kit: bool) {
        if is_kit && self.needs_8051_kit_mode() {
            self.advance();
        }
    }

    pub fn on_8086_kit_mode(&mut self, is_kit: bool) {
        if is_kit && self.needs_8086_kit_mode() {
            self.advance();
        }
    }

    pub fn on_8051_key(&mut self, key: Key8051) {
        if let Some(target) = self.target_key_8051() {
            if target == key {
                self.advance();
            }
        }
    }

    pub fn on_8086_key(&mut self, key: Key8086) {
        if let Some(target) = self.target_key_8086() {
            if target == key {
                self.advance();
            }
        }
    }

    fn advance(&mut self) {
        if self.current_idx + 1 < self.steps.len() {
            self.current_idx += 1;
        } else {
            self.completed = true;
        }
    }
}

/// Exact walkthrough from AAUB MDA-8051 Exp 01 Pages 8-9:
/// Load MOV A,#0F7H / MOV P1,A / JMP 8028H (74 F7 F5 90 02 80 28) at 2000H and execute!
pub fn mda8051_exp01_walkthrough() -> Vec<TutorStep> {
    vec![
        TutorStep {
            instruction: "Set Jumper P1 to KIT (Machine Code Mode)".into(),
            expected_display: "Mode: KIT".into(),
            target: TutorTarget::Ensure8051KitMode,
        },
        TutorStep {
            instruction: "Press RES to enter monitor prompt".into(),
            expected_display: "8051 > input ? / -".into(),
            target: TutorTarget::Press8051(Key8051::Res),
        },
        TutorStep {
            instruction: "Press AD to view start address 2000H".into(),
            expected_display: "Addr. 2000_  Data FF".into(),
            target: TutorTarget::Press8051(Key8051::Ad),
        },
        TutorStep {
            instruction: "Press DA to move cursor to Data field".into(),
            expected_display: "Addr. 2000   Data FF_".into(),
            target: TutorTarget::Press8051(Key8051::Da),
        },
        TutorStep {
            instruction: "Enter first nibble '7' (MOV A, #imm opcode 74H)".into(),
            expected_display: "Data 07_".into(),
            target: TutorTarget::Press8051(Key8051::Hex(0x7)),
        },
        TutorStep {
            instruction: "Enter second nibble '4' -> 74H at 2000H".into(),
            expected_display: "Addr. 2000   Data 74_".into(),
            target: TutorTarget::Press8051(Key8051::Hex(0x4)),
        },
        TutorStep {
            instruction: "Press '+' to advance to 2001H".into(),
            expected_display: "Addr. 2001   Data FF_".into(),
            target: TutorTarget::Press8051(Key8051::Plus),
        },
        TutorStep {
            instruction: "Enter 'F' (for F7H immediate)".into(),
            expected_display: "Data 0F_".into(),
            target: TutorTarget::Press8051(Key8051::Hex(0xF)),
        },
        TutorStep {
            instruction: "Enter '7' -> F7H at 2001H".into(),
            expected_display: "Addr. 2001   Data F7_".into(),
            target: TutorTarget::Press8051(Key8051::Hex(0x7)),
        },
        TutorStep {
            instruction: "Press '+' to advance to 2002H".into(),
            expected_display: "Addr. 2002".into(),
            target: TutorTarget::Press8051(Key8051::Plus),
        },
        TutorStep {
            instruction: "Enter 'F' (MOV direct, A opcode F5H)".into(),
            expected_display: "Data 0F_".into(),
            target: TutorTarget::Press8051(Key8051::Hex(0xF)),
        },
        TutorStep {
            instruction: "Enter '5' -> F5H at 2002H".into(),
            expected_display: "Addr. 2002   Data F5_".into(),
            target: TutorTarget::Press8051(Key8051::Hex(0x5)),
        },
        TutorStep {
            instruction: "Press '+' to advance to 2003H".into(),
            expected_display: "Addr. 2003".into(),
            target: TutorTarget::Press8051(Key8051::Plus),
        },
        TutorStep {
            instruction: "Enter '9' (P1 SFR address 90H)".into(),
            expected_display: "Data 09_".into(),
            target: TutorTarget::Press8051(Key8051::Hex(0x9)),
        },
        TutorStep {
            instruction: "Enter '0' -> 90H at 2003H".into(),
            expected_display: "Addr. 2003   Data 90_".into(),
            target: TutorTarget::Press8051(Key8051::Hex(0x0)),
        },
        TutorStep {
            instruction: "Press '+' to advance to 2004H".into(),
            expected_display: "Addr. 2004".into(),
            target: TutorTarget::Press8051(Key8051::Plus),
        },
        TutorStep {
            instruction: "Enter '0' (LJMP opcode 02H)".into(),
            expected_display: "Data 00_".into(),
            target: TutorTarget::Press8051(Key8051::Hex(0x0)),
        },
        TutorStep {
            instruction: "Enter '2' -> 02H at 2004H".into(),
            expected_display: "Addr. 2004   Data 02_".into(),
            target: TutorTarget::Press8051(Key8051::Hex(0x2)),
        },
        TutorStep {
            instruction: "Press '+' to advance to 2005H".into(),
            expected_display: "Addr. 2005".into(),
            target: TutorTarget::Press8051(Key8051::Plus),
        },
        TutorStep {
            instruction: "Enter '8' (high byte of 8028H monitor return)".into(),
            expected_display: "Data 08_".into(),
            target: TutorTarget::Press8051(Key8051::Hex(0x8)),
        },
        TutorStep {
            instruction: "Enter '0' -> 80H at 2005H".into(),
            expected_display: "Addr. 2005   Data 80_".into(),
            target: TutorTarget::Press8051(Key8051::Hex(0x0)),
        },
        TutorStep {
            instruction: "Press '+' to advance to 2006H".into(),
            expected_display: "Addr. 2006".into(),
            target: TutorTarget::Press8051(Key8051::Plus),
        },
        TutorStep {
            instruction: "Enter '2' (low byte of 8028H)".into(),
            expected_display: "Data 02_".into(),
            target: TutorTarget::Press8051(Key8051::Hex(0x2)),
        },
        TutorStep {
            instruction: "Enter '8' -> 28H at 2006H".into(),
            expected_display: "Addr. 2006   Data 28_".into(),
            target: TutorTarget::Press8051(Key8051::Hex(0x8)),
        },
        TutorStep {
            instruction: "Press RES to return to prompt before running".into(),
            expected_display: "8051 > input ?".into(),
            target: TutorTarget::Press8051(Key8051::Res),
        },
        TutorStep {
            instruction: "Press AD to point to start address 2000H".into(),
            expected_display: "Addr. 2000_".into(),
            target: TutorTarget::Press8051(Key8051::Ad),
        },
        TutorStep {
            instruction: "Press GO to execute program & return registers!".into(),
            expected_display: "A=F7 B=00 PSW=01 / SP=50 DPTR=0000 (+ LED5 ON!)".into(),
            target: TutorTarget::Press8051(Key8051::Go),
        },
    ]
}

/// Guided manual opcode walkthrough for MDA-8086 Bonus Exp 01:
/// B0 0F E6 1B F4 -> turn on all 4 LEDs via CS2 Port B (1BH) manually!
pub fn mda8086_manual_walkthrough() -> Vec<TutorStep> {
    vec![
        TutorStep {
            instruction: "Switch MDA-8086 Mode to KIT (Manual Keypad)".into(),
            expected_display: "Mode: KIT".into(),
            target: TutorTarget::Ensure8086KitMode,
        },
        TutorStep {
            instruction: "Press RES to reset at 0000:1000H".into(),
            expected_display: "MDA-8086 VER 9.1 / 8086 > input ?".into(),
            target: TutorTarget::Press8086(Key8086::Res),
        },
        TutorStep {
            instruction: "Press DA to edit opcode byte at 1000H".into(),
            expected_display: "0000:1000   00_".into(),
            target: TutorTarget::Press8086(Key8086::Da),
        },
        TutorStep {
            instruction: "Enter 'B' (MOV AL, imm8)".into(),
            expected_display: "0000:1000   0B_".into(),
            target: TutorTarget::Press8086(Key8086::Hex(0xB)),
        },
        TutorStep {
            instruction: "Enter '0' -> B0H".into(),
            expected_display: "0000:1000   B0_".into(),
            target: TutorTarget::Press8086(Key8086::Hex(0x0)),
        },
        TutorStep {
            instruction: "Press '+' to advance to 1001H".into(),
            expected_display: "0000:1001   00_".into(),
            target: TutorTarget::Press8086(Key8086::Plus),
        },
        TutorStep {
            instruction: "Enter '8' (Control word 80H: all ports output)".into(),
            expected_display: "0000:1001   08_".into(),
            target: TutorTarget::Press8086(Key8086::Hex(0x8)),
        },
        TutorStep {
            instruction: "Enter '0' -> 80H".into(),
            expected_display: "0000:1001   80_".into(),
            target: TutorTarget::Press8086(Key8086::Hex(0x0)),
        },
        TutorStep {
            instruction: "Press '+' to 1002H".into(),
            expected_display: "0000:1002   00_".into(),
            target: TutorTarget::Press8086(Key8086::Plus),
        },
        TutorStep {
            instruction: "Enter 'E' (OUT imm8, AL)".into(),
            expected_display: "0000:1002   0E_".into(),
            target: TutorTarget::Press8086(Key8086::Hex(0xE)),
        },
        TutorStep {
            instruction: "Enter '6' -> E6H".into(),
            expected_display: "0000:1002   E6_".into(),
            target: TutorTarget::Press8086(Key8086::Hex(0x6)),
        },
        TutorStep {
            instruction: "Press '+' to 1003H".into(),
            expected_display: "0000:1003   00_".into(),
            target: TutorTarget::Press8086(Key8086::Plus),
        },
        TutorStep {
            instruction: "Enter '1' (Port 1FH = 8255 Control)".into(),
            expected_display: "0000:1003   01_".into(),
            target: TutorTarget::Press8086(Key8086::Hex(0x1)),
        },
        TutorStep {
            instruction: "Enter 'F' -> 1FH".into(),
            expected_display: "0000:1003   1F_".into(),
            target: TutorTarget::Press8086(Key8086::Hex(0xF)),
        },
        TutorStep {
            instruction: "Press '+' to 1004H (MOV AL, 0FH)".into(),
            expected_display: "0000:1004   00_".into(),
            target: TutorTarget::Press8086(Key8086::Plus),
        },
        TutorStep {
            instruction: "Enter 'B'".into(),
            expected_display: "0000:1004   0B_".into(),
            target: TutorTarget::Press8086(Key8086::Hex(0xB)),
        },
        TutorStep {
            instruction: "Enter '0' -> B0H".into(),
            expected_display: "0000:1004   B0_".into(),
            target: TutorTarget::Press8086(Key8086::Hex(0x0)),
        },
        TutorStep {
            instruction: "Press '+' to 1005H".into(),
            expected_display: "0000:1005   00_".into(),
            target: TutorTarget::Press8086(Key8086::Plus),
        },
        TutorStep {
            instruction: "Enter '0'".into(),
            expected_display: "0000:1005   00_".into(),
            target: TutorTarget::Press8086(Key8086::Hex(0x0)),
        },
        TutorStep {
            instruction: "Enter 'F' -> 0FH (LED11-LED14 ON)".into(),
            expected_display: "0000:1005   0F_".into(),
            target: TutorTarget::Press8086(Key8086::Hex(0xF)),
        },
        TutorStep {
            instruction: "Press '+' to 1006H (OUT 1BH, AL)".into(),
            expected_display: "0000:1006   00_".into(),
            target: TutorTarget::Press8086(Key8086::Plus),
        },
        TutorStep {
            instruction: "Enter 'E'".into(),
            expected_display: "0000:1006   0E_".into(),
            target: TutorTarget::Press8086(Key8086::Hex(0xE)),
        },
        TutorStep {
            instruction: "Enter '6' -> E6H".into(),
            expected_display: "0000:1006   E6_".into(),
            target: TutorTarget::Press8086(Key8086::Hex(0x6)),
        },
        TutorStep {
            instruction: "Press '+' to 1007H".into(),
            expected_display: "0000:1007   00_".into(),
            target: TutorTarget::Press8086(Key8086::Plus),
        },
        TutorStep {
            instruction: "Enter '1'".into(),
            expected_display: "0000:1007   01_".into(),
            target: TutorTarget::Press8086(Key8086::Hex(0x1)),
        },
        TutorStep {
            instruction: "Enter 'B' -> 1BH (Port B)".into(),
            expected_display: "0000:1007   1B_".into(),
            target: TutorTarget::Press8086(Key8086::Hex(0xB)),
        },
        TutorStep {
            instruction: "Press '+' to 1008H and enter HLT (F4H)".into(),
            expected_display: "0000:1008   00_".into(),
            target: TutorTarget::Press8086(Key8086::Plus),
        },
        TutorStep {
            instruction: "Enter 'F'".into(),
            expected_display: "0000:1008   0F_".into(),
            target: TutorTarget::Press8086(Key8086::Hex(0xF)),
        },
        TutorStep {
            instruction: "Enter '4' -> F4H (HLT)".into(),
            expected_display: "0000:1008   F4_".into(),
            target: TutorTarget::Press8086(Key8086::Hex(0x4)),
        },
        TutorStep {
            instruction: "Press AD then 1,0,0,0 to point to start address 1000H".into(),
            expected_display: "0000:1008_".into(),
            target: TutorTarget::Press8086(Key8086::Ad),
        },
        TutorStep {
            instruction: "Enter '1'".into(),
            expected_display: "0000:0001_".into(),
            target: TutorTarget::Press8086(Key8086::Hex(0x1)),
        },
        TutorStep {
            instruction: "Enter '0'".into(),
            expected_display: "0000:0010_".into(),
            target: TutorTarget::Press8086(Key8086::Hex(0x0)),
        },
        TutorStep {
            instruction: "Enter '0'".into(),
            expected_display: "0000:0100_".into(),
            target: TutorTarget::Press8086(Key8086::Hex(0x0)),
        },
        TutorStep {
            instruction: "Enter '0' -> 1000H".into(),
            expected_display: "0000:1000_  B0".into(),
            target: TutorTarget::Press8086(Key8086::Hex(0x0)),
        },
        TutorStep {
            instruction: "Press GO to turn on LED11..LED14!".into(),
            expected_display: "AX=000F BX=0000 / IP=1009 (LED11-14 lit!)".into(),
            target: TutorTarget::Press8086(Key8086::Go),
        },
    ]
}
