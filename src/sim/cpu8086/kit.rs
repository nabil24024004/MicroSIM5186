use super::assembler::{assemble_8086, Assemble8086Result};
use super::{Cpu8086, IoBus8086, CLOCK_HZ_8086};
use crate::sim::peripherals::{Adc0804, DotMatrix8x8, Lcd16x2, SevenSegDisplay, StepperMotor};
use crate::sim::ppi8255::Ppi8255;
use crate::sim::{BreakpointSet, KitMode, RunState, SpeakerTracker};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key8086 {
    Res,
    Mon,
    Ad,
    Colon,
    Da,
    Plus,
    Minus,
    Go,
    Stp,
    Reg,
    Hex(u8),
}

impl Key8086 {
    pub fn label(self) -> &'static str {
        match self {
            Key8086::Res => "RES",
            Key8086::Mon => "MON",
            Key8086::Ad => "AD",
            Key8086::Colon => ":",
            Key8086::Da => "DA",
            Key8086::Plus => "+",
            Key8086::Minus => "-",
            Key8086::Go => "GO",
            Key8086::Stp => "STP",
            Key8086::Reg => "REG",
            Key8086::Hex(n) => match n {
                0x0 => "0",
                0x1 => "1",
                0x2 => "2",
                0x3 => "3",
                0x4 => "4",
                0x5 => "5",
                0x6 => "6",
                0x7 => "7",
                0x8 => "8",
                0x9 => "9",
                0xA => "A",
                0xB => "B",
                0xC => "C",
                0xD => "D",
                0xE => "E",
                0xF => "F",
                _ => "?",
            },
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MonitorState8086 {
    PowerOnBanner,
    ReadyPrompt,
    SegEntry { first_hex: bool },
    AddrEntry { first_hex: bool },
    DataEntry { first_hex: bool },
    RegInspect { reg_idx: usize, first_hex: bool },
    Stepping,
    Running,
    HaltedRegView,
}

const REG_NAMES_8086: [&str; 14] = [
    "AX", "BX", "CX", "DX", "SP", "BP", "SI", "DI", "CS", "DS", "ES", "SS", "IP", "FL",
];

#[derive(Debug, Clone)]
pub struct Mda8086Kit {
    pub cpu: Cpu8086,
    /// 8255A-CS1: 18H (Port A), 1AH (Port B), 1CH (Port C), 1EH (Control) -> Dot Matrix & ADC
    pub ppi_cs1: Ppi8255,
    /// 8255A-CS2: 19H (Port A = FND1 7-Seg), 1BH (Port B = LED11..14), 1DH (Port C = Stepper), 1FH (Control)
    pub ppi_cs2: Ppi8255,
    pub fnd1: SevenSegDisplay,
    /// Authentic MDA-8086 VER 9.1 16x2 Character LCD Display
    pub lcd: Lcd16x2,
    pub dot_matrix: DotMatrix8x8,
    pub stepper: StepperMotor,
    pub adc: Adc0804,
    pub speaker: SpeakerTracker,
    pub power_on: bool,
    pub mode: KitMode,
    pub cable_p3_led_7seg: bool, // P3/P4 connector enabling LED11..14, FND1, Stepper
    pub cable_dot_adc: bool,     // CS1 Dot Matrix & ADC connected
    pub monitor_state: MonitorState8086,
    pub edit_seg: u16,
    pub edit_addr: u16,
    pub entry_seg: u16,
    pub entry_addr: u16,
    pub ram_written: bool,
    pub run_state: RunState,
    pub breakpoints: BreakpointSet,
    pub last_asm: Option<Assemble8086Result>,
    pub terminal_lines: Vec<String>,
    pub subcycle_accum: f64,
}

impl Default for Mda8086Kit {
    fn default() -> Self {
        let mut lcd = Lcd16x2::default();
        lcd.set_lines("Serial monitor !", "WWW.MIDASENG.COM");
        Self {
            cpu: Cpu8086::default(),
            ppi_cs1: Ppi8255::new("8255A-CS1 (18H/1AH/1CH/1EH)"),
            ppi_cs2: Ppi8255::new("8255A-CS2 (19H/1BH/1DH/1FH)"),
            fnd1: SevenSegDisplay::default(),
            lcd,
            dot_matrix: DotMatrix8x8::default(),
            stepper: StepperMotor::default(),
            adc: Adc0804::default(),
            speaker: SpeakerTracker::default(),
            power_on: true,
            mode: KitMode::Pc,
            cable_p3_led_7seg: true,
            cable_dot_adc: true,
            monitor_state: MonitorState8086::PowerOnBanner,
            edit_seg: 0x0000,
            edit_addr: 0x1000,
            entry_seg: 0x0000,
            entry_addr: 0x1000,
            ram_written: false,
            run_state: RunState::Stopped,
            breakpoints: BreakpointSet::default(),
            last_asm: None,
            terminal_lines: vec![
                "MDA-WinIDE8086 Serial Monitor Connected.".to_string(),
                "Press AL to Assemble & Load, then type G [Enter] to run.".to_string(),
            ],
            subcycle_accum: 0.0,
        }
    }
}

struct BusBridge86<'a> {
    ppi_cs1: &'a mut Ppi8255,
    ppi_cs2: &'a mut Ppi8255,
    fnd1: &'a mut SevenSegDisplay,
    lcd: &'a mut Lcd16x2,
    dot_matrix: &'a mut DotMatrix8x8,
    stepper: &'a mut StepperMotor,
    adc: &'a mut Adc0804,
    speaker: &'a mut SpeakerTracker,
    cable_p3: bool,
    cable_cs1: bool,
    halted_event: Option<String>,
}

impl<'a> IoBus8086 for BusBridge86<'a> {
    fn port_in_8(&mut self, port: u16, _cycle: u64) -> u8 {
        match port {
            // 8255A-CS1 (even addresses 18H, 1AH, 1CH, 1EH)
            0x18 => {
                if self.cable_cs1 && self.ppi_cs1.port_a_is_input() {
                    self.adc.read()
                } else {
                    self.ppi_cs1.read_port(0)
                }
            }
            0x1A => self.ppi_cs1.read_port(1),
            0x1C => self.ppi_cs1.read_port(2),
            0x1E => self.ppi_cs1.read_port(3),

            // 8255A-CS2 (odd addresses 19H, 1BH, 1DH, 1FH)
            0x19 => self.ppi_cs2.read_port(0),
            0x1B => self.ppi_cs2.read_port(1),
            0x1D => self.ppi_cs2.read_port(2),
            0x1F => self.ppi_cs2.read_port(3),

            // Standalone ADC port
            0x08 | 0x20 => self.adc.read(),
            _ => 0xFF,
        }
    }

    fn port_out_8(&mut self, port: u16, val: u8, cycle: u64) {
        match port {
            // MDA-8086 on-board LCD I/O ports (00H = command/IR, 02H = data/DR)
            0x00 => self.lcd.command(val),
            0x02 => self.lcd.write_char(val),

            // 8255A-CS1: 18H=A, 1AH=B, 1CH=C, 1EH=Ctrl
            0x18 | 0x1A | 0x1C | 0x1E => {
                let idx = ((port - 0x18) >> 1) as u8;
                self.ppi_cs1.write_port(idx, val);
                if self.cable_cs1 {
                    let row = self.ppi_cs1.effective_a();
                    let col = if !self.ppi_cs1.port_b_is_input() {
                        self.ppi_cs1.effective_b()
                    } else {
                        self.ppi_cs1.effective_c()
                    };
                    self.dot_matrix.drive(row, col, false, true);
                }
            }
            // 8255A-CS2: 19H=A (FND1), 1BH=B (LED11..14), 1DH=C (Stepper), 1FH=Ctrl
            0x19 | 0x1B | 0x1D | 0x1F => {
                let idx = ((port - 0x19) >> 1) as u8;
                self.ppi_cs2.write_port(idx, val);
                if self.cable_p3 {
                    if !self.ppi_cs2.port_a_is_input() {
                        self.fnd1.set_ca(self.ppi_cs2.effective_a());
                    }
                    if !self.ppi_cs2.port_c_lower_is_input() {
                        self.stepper.drive_nibble(self.ppi_cs2.effective_c() & 0x0F);
                    }
                }
            }
            // Speaker / Tone ports (PC-style 0x61 or MDA aux speaker 0x22 / 0x0A)
            0x61 | 0x22 | 0x0A => {
                self.speaker.record_write(val, cycle, CLOCK_HZ_8086, false);
            }
            0x08 | 0x20 => {
                self.adc.start_conversion();
            }
            _ => {}
        }
    }

    fn on_halt_or_int(&mut self, cpu: &Cpu8086, int_num: Option<u8>) {
        match int_num {
            None => self.halted_event = Some("CPU HLT executed.".to_string()),
            Some(3) => self.halted_event = Some("INT 3 breakpoint reached.".to_string()),
            Some(0x21) if cpu.ah() == 0x4C => {
                self.halted_event = Some(format!("INT 21H/4CH exit (code {:02X}H).", cpu.al()));
            }
            Some(v) => {
                self.halted_event = Some(format!("INT {:02X}H monitor trap.", v));
            }
        }
    }
}

impl Mda8086Kit {
    pub fn set_power(&mut self, on: bool) {
        self.power_on = on;
        if on {
            self.cpu.reset();
            self.fnd1.reset();
            self.lcd.display_on = true;
            self.set_mode_lcd_banner();
            self.run_state = RunState::MonitorWaiting;
        } else {
            self.fnd1.reset();
            self.lcd.clear();
            self.lcd.display_on = false;
            self.dot_matrix.reset();
            self.speaker.reset();
            self.run_state = RunState::Stopped;
        }
    }

    pub fn set_mode(&mut self, mode: KitMode) {
        self.mode = mode;
        if self.power_on {
            self.lcd.display_on = true;
            self.set_mode_lcd_banner();
            if self.run_state.is_running() {
                self.run_state = RunState::MonitorWaiting;
            }
        }
    }

    fn set_mode_lcd_banner(&mut self) {
        match self.mode {
            KitMode::Pc => {
                self.lcd.set_lines("Serial monitor !", "WWW.MIDASENG.COM");
                self.monitor_state = MonitorState8086::PowerOnBanner;
            }
            KitMode::Kit => {
                self.lcd.set_lines("MDA-8086 VER 9.1", "8086 > input ?");
                self.monitor_state = MonitorState8086::ReadyPrompt;
            }
        }
    }

    pub fn hard_reset(&mut self) {
        self.cpu.reset();
        self.ppi_cs1.reset();
        self.ppi_cs2.reset();
        self.fnd1.reset();
        self.dot_matrix.reset();
        self.stepper.reset();
        self.speaker.reset();
        self.subcycle_accum = 0.0;
        self.edit_seg = 0x0000;
        self.edit_addr = 0x1000;
        self.entry_seg = 0x0000;
        self.entry_addr = 0x1000;
        if self.power_on {
            self.lcd.display_on = true;
            self.set_mode_lcd_banner();
            self.run_state = RunState::MonitorWaiting;
        }
    }

    /// LED11..LED14 (indices 0..3) wired to 8255A-CS2 Port B (1BH) bits 0..3 (active-high).
    pub fn led_states(&self) -> [bool; 4] {
        if !self.power_on || !self.cable_p3_led_7seg || self.ppi_cs2.port_b_is_input() {
            return [false; 4];
        }
        let pb = self.ppi_cs2.effective_b();
        [
            (pb & 0x01) != 0, // LED11
            (pb & 0x02) != 0, // LED12
            (pb & 0x04) != 0, // LED13
            (pb & 0x08) != 0, // LED14
        ]
    }

    fn read_reg_by_idx(&self, idx: usize) -> u16 {
        match idx % 14 {
            0 => self.cpu.ax,
            1 => self.cpu.bx,
            2 => self.cpu.cx,
            3 => self.cpu.dx,
            4 => self.cpu.sp,
            5 => self.cpu.bp,
            6 => self.cpu.si,
            7 => self.cpu.di,
            8 => self.cpu.cs,
            9 => self.cpu.ds,
            10 => self.cpu.es,
            11 => self.cpu.ss,
            12 => self.cpu.ip,
            _ => self.cpu.flags,
        }
    }

    fn write_reg_by_idx(&mut self, idx: usize, val: u16) {
        match idx % 14 {
            0 => self.cpu.ax = val,
            1 => self.cpu.bx = val,
            2 => self.cpu.cx = val,
            3 => self.cpu.dx = val,
            4 => self.cpu.sp = val,
            5 => self.cpu.bp = val,
            6 => self.cpu.si = val,
            7 => self.cpu.di = val,
            8 => self.cpu.cs = val,
            9 => self.cpu.ds = val,
            10 => self.cpu.es = val,
            11 => self.cpu.ss = val,
            12 => self.cpu.ip = val,
            _ => self.cpu.flags = val,
        }
    }

    fn refresh_monitor_lcd(&mut self) {
        let b = self.cpu.read8(self.edit_seg, self.edit_addr);
        match self.monitor_state {
            MonitorState8086::SegEntry { .. } => {
                let l1 = format!("{:04X}_:{:04X}   {:02X}", self.edit_seg, self.edit_addr, b);
                self.lcd.set_lines(&l1, "Seg entry :=Off");
            }
            MonitorState8086::AddrEntry { .. } => {
                let l1 = format!("{:04X}:{:04X}_   {:02X}", self.edit_seg, self.edit_addr, b);
                self.lcd.set_lines(&l1, "AD:Off :=Seg DA");
            }
            MonitorState8086::DataEntry { .. } => {
                let l1 = format!("{:04X}:{:04X}   {:02X}_", self.edit_seg, self.edit_addr, b);
                self.lcd.set_lines(&l1, "+/-:Next  GO:Run");
            }
            MonitorState8086::RegInspect { reg_idx, .. } => {
                let name = REG_NAMES_8086[reg_idx % 14];
                let val = self.read_reg_by_idx(reg_idx);
                let l1 = format!("REG {} = {:04X}_", name, val);
                self.lcd.set_lines(&l1, "+/-/REG=Next 0-F");
            }
            MonitorState8086::Stepping | MonitorState8086::HaltedRegView => {
                let l1 = format!("AX={:04X} BX={:04X}", self.cpu.ax, self.cpu.bx);
                let l2 = format!("IP={:04X} FL={:04X}", self.cpu.ip, self.cpu.flags);
                self.lcd.set_lines(&l1, &l2);
            }
            MonitorState8086::Running => {
                let l2 = format!("CS:IP={:04X}:{:04X}", self.cpu.cs, self.cpu.ip);
                self.lcd.set_lines("MDA-8086 RUNNING", &l2);
            }
            MonitorState8086::PowerOnBanner => {
                self.lcd.set_lines("Serial monitor !", "WWW.MIDASENG.COM");
            }
            MonitorState8086::ReadyPrompt => {
                self.lcd.set_lines("MDA-8086 VER 9.1", "8086 > input ?");
            }
        }
    }

    pub fn press_key(&mut self, key: Key8086) {
        if !self.power_on {
            return;
        }
        match key {
            Key8086::Res => {
                // Warm hardware reset: reset CPU & PPIs/peripherals while preserving user RAM bytes
                self.cpu.reset();
                self.ppi_cs1.reset();
                self.ppi_cs2.reset();
                self.fnd1.reset();
                self.dot_matrix.reset();
                self.stepper.reset();
                self.speaker.reset();
                self.edit_seg = 0x0000;
                self.edit_addr = 0x1000;
                self.entry_seg = 0x0000;
                self.entry_addr = 0x1000;
                self.run_state = RunState::MonitorWaiting;
                self.lcd.display_on = true;
                self.set_mode_lcd_banner();
                return;
            }
            Key8086::Mon => {
                // Soft Monitor break: pause running program cleanly & show live registers on LCD
                self.run_state = RunState::MonitorWaiting;
                self.monitor_state = MonitorState8086::HaltedRegView;
                self.refresh_monitor_lcd();
                self.terminal_lines.push(format!(
                    "MON break at {:04X}:{:04X} AX={:04X} BX={:04X}",
                    self.cpu.cs, self.cpu.ip, self.cpu.ax, self.cpu.bx
                ));
                return;
            }
            _ => {}
        }

        if self.mode != KitMode::Kit {
            self.terminal_lines
                .push("[Note] Switch SELECT MODE to KIT for manual keypad operation.".to_string());
            return;
        }

        match key {
            Key8086::Ad => {
                self.entry_seg = self.edit_seg;
                self.entry_addr = self.edit_addr;
                self.monitor_state = MonitorState8086::AddrEntry { first_hex: true };
                self.run_state = RunState::MonitorWaiting;
                self.refresh_monitor_lcd();
            }
            Key8086::Colon => {
                self.entry_seg = self.edit_seg;
                self.entry_addr = self.edit_addr;
                self.monitor_state = match self.monitor_state {
                    MonitorState8086::SegEntry { .. } => {
                        MonitorState8086::AddrEntry { first_hex: true }
                    }
                    _ => MonitorState8086::SegEntry { first_hex: true },
                };
                self.run_state = RunState::MonitorWaiting;
                self.refresh_monitor_lcd();
            }
            Key8086::Da => {
                if !matches!(self.monitor_state, MonitorState8086::DataEntry { .. }) {
                    self.entry_seg = self.edit_seg;
                    self.entry_addr = self.edit_addr;
                }
                self.monitor_state = MonitorState8086::DataEntry { first_hex: true };
                self.run_state = RunState::MonitorWaiting;
                self.refresh_monitor_lcd();
            }
            Key8086::Plus => {
                if let MonitorState8086::RegInspect { reg_idx, .. } = self.monitor_state {
                    self.monitor_state = MonitorState8086::RegInspect {
                        reg_idx: (reg_idx + 1) % 14,
                        first_hex: true,
                    };
                } else {
                    self.edit_addr = self.edit_addr.wrapping_add(1);
                    self.monitor_state = MonitorState8086::DataEntry { first_hex: true };
                }
                self.refresh_monitor_lcd();
            }
            Key8086::Minus => {
                if let MonitorState8086::RegInspect { reg_idx, .. } = self.monitor_state {
                    self.monitor_state = MonitorState8086::RegInspect {
                        reg_idx: (reg_idx + 13) % 14,
                        first_hex: true,
                    };
                } else {
                    self.edit_addr = self.edit_addr.wrapping_sub(1);
                    self.monitor_state = MonitorState8086::DataEntry { first_hex: true };
                }
                self.refresh_monitor_lcd();
            }
            Key8086::Reg => {
                let next_idx = match self.monitor_state {
                    MonitorState8086::RegInspect { reg_idx, .. } => (reg_idx + 1) % 14,
                    _ => 0,
                };
                self.monitor_state = MonitorState8086::RegInspect {
                    reg_idx: next_idx,
                    first_hex: true,
                };
                self.run_state = RunState::MonitorWaiting;
                self.refresh_monitor_lcd();
            }
            Key8086::Hex(n) => match self.monitor_state {
                MonitorState8086::SegEntry { first_hex } => {
                    self.edit_seg = if first_hex {
                        n as u16
                    } else {
                        (self.edit_seg << 4) | (n as u16)
                    };
                    self.entry_seg = self.edit_seg;
                    self.monitor_state = MonitorState8086::SegEntry { first_hex: false };
                    self.refresh_monitor_lcd();
                }
                MonitorState8086::AddrEntry { first_hex } => {
                    self.edit_addr = if first_hex {
                        n as u16
                    } else {
                        (self.edit_addr << 4) | (n as u16)
                    };
                    self.entry_addr = self.edit_addr;
                    self.monitor_state = MonitorState8086::AddrEntry { first_hex: false };
                    self.refresh_monitor_lcd();
                }
                MonitorState8086::DataEntry { first_hex } => {
                    let cur = self.cpu.read8(self.edit_seg, self.edit_addr);
                    let next = if first_hex {
                        n
                    } else {
                        (cur << 4) | (n & 0x0F)
                    };
                    self.cpu.write8(self.edit_seg, self.edit_addr, next);
                    self.ram_written = true;
                    self.monitor_state = MonitorState8086::DataEntry { first_hex: false };
                    self.refresh_monitor_lcd();
                }
                MonitorState8086::RegInspect { reg_idx, first_hex } => {
                    let cur = self.read_reg_by_idx(reg_idx);
                    let next = if first_hex {
                        n as u16
                    } else {
                        (cur << 4) | (n as u16)
                    };
                    self.write_reg_by_idx(reg_idx, next);
                    self.monitor_state = MonitorState8086::RegInspect {
                        reg_idx,
                        first_hex: false,
                    };
                    self.refresh_monitor_lcd();
                }
                MonitorState8086::ReadyPrompt
                | MonitorState8086::PowerOnBanner
                | MonitorState8086::HaltedRegView
                | MonitorState8086::Stepping => {
                    self.lcd.set_lines("8086 > input ?", "Press AD,DA,REG");
                }
                MonitorState8086::Running => {}
            },
            Key8086::Go => {
                if !self.ram_written {
                    self.lcd.set_lines("No code in RAM!", "Use AD/DA or Run");
                    self.terminal_lines.push(format!(
                        "[KIT] No machine code at {:04X}:{:04X}. Enter opcodes with AD/DA, or click Run to execute editor code in PC mode.",
                        self.entry_seg, self.entry_addr
                    ));
                    self.run_state = RunState::MonitorWaiting;
                    return;
                }
                self.cpu.halted = false;
                if !matches!(self.monitor_state, MonitorState8086::Stepping) {
                    self.cpu.cs = self.entry_seg;
                    self.cpu.ip = self.entry_addr;
                }
                self.monitor_state = MonitorState8086::Running;
                self.run_state = RunState::Running;
                self.refresh_monitor_lcd();
            }
            Key8086::Stp => {
                if !self.ram_written {
                    self.lcd.set_lines("No code in RAM!", "Use AD/DA or Run");
                    self.terminal_lines.push(format!(
                        "[KIT] No machine code at {:04X}:{:04X}. Enter opcodes with AD/DA, or click Step in PC mode.",
                        self.entry_seg, self.entry_addr
                    ));
                    self.run_state = RunState::MonitorWaiting;
                    return;
                }
                if !matches!(
                    self.monitor_state,
                    MonitorState8086::Stepping | MonitorState8086::Running
                ) {
                    self.cpu.halted = false;
                    self.cpu.cs = self.entry_seg;
                    self.cpu.ip = self.entry_addr;
                }
                self.step_one();
                if matches!(self.run_state, RunState::Paused) {
                    self.monitor_state = MonitorState8086::Stepping;
                    self.refresh_monitor_lcd();
                }
            }
            Key8086::Res | Key8086::Mon => {}
        }
    }

    pub fn assemble_and_load(&mut self, source: &str) -> Assemble8086Result {
        let res = assemble_8086(source);
        if res.ok() {
            self.cpu.reset();
            self.cpu.clear_ram();
            self.ppi_cs1.reset();
            self.ppi_cs2.reset();
            self.fnd1.reset();
            for (&off, &b) in &res.bytes {
                self.cpu.write8(self.cpu.cs, off, b);
            }
            self.cpu.ip = res.entry;
            self.edit_seg = self.cpu.cs;
            self.edit_addr = res.entry;
            self.entry_seg = self.cpu.cs;
            self.entry_addr = res.entry;
            self.ram_written = true;
            self.breakpoints
                .set_mapping(res.line_to_addr.clone(), res.addr_to_line.clone());
            self.run_state = RunState::Paused;
            self.monitor_state = MonitorState8086::Stepping;
            if self.power_on {
                self.lcd.display_on = true;
                self.lcd.set_lines(
                    &format!("Loaded {} bytes", res.bytes.len()),
                    &format!("CS:IP={:04X}:{:04X}", self.cpu.cs, res.entry),
                );
            }
            self.terminal_lines.push(format!(
                "AL: Loaded {} bytes at CS:{:04X}H (entry {:04X}H). Type G to run.",
                res.bytes.len(),
                res.origin,
                res.entry
            ));
            self.last_asm = Some(res.clone());
        } else {
            self.terminal_lines.push(format!(
                "Assembly failed with {} error(s).",
                res.errors.len()
            ));
        }
        res
    }

    pub fn step_one(&mut self) {
        if !self.power_on {
            return;
        }
        let halt_msg;
        let res = {
            let mut bus = BusBridge86 {
                ppi_cs1: &mut self.ppi_cs1,
                ppi_cs2: &mut self.ppi_cs2,
                fnd1: &mut self.fnd1,
                lcd: &mut self.lcd,
                dot_matrix: &mut self.dot_matrix,
                stepper: &mut self.stepper,
                adc: &mut self.adc,
                speaker: &mut self.speaker,
                cable_p3: self.cable_p3_led_7seg,
                cable_cs1: self.cable_dot_adc,
                halted_event: None,
            };
            let r = self.cpu.step(&mut bus);
            halt_msg = bus.halted_event;
            r
        };
        match res {
            Ok(_) => {
                if let Some(msg) = halt_msg {
                    self.run_state = RunState::MonitorWaiting;
                    self.monitor_state = MonitorState8086::HaltedRegView;
                    self.refresh_monitor_lcd();
                    self.terminal_lines.push(msg);
                } else {
                    self.run_state = RunState::Paused;
                }
            }
            Err(e) => {
                self.run_state = RunState::Fault(e.clone());
                self.monitor_state = MonitorState8086::ReadyPrompt;
                self.lcd.set_lines("8086 CPU FAULT!", &e);
                self.terminal_lines.push(format!("8086 Fault: {}", e));
            }
        }
    }

    pub fn tick(&mut self, dt_sec: f32) {
        self.dot_matrix.decay(dt_sec);
        self.speaker.decay(dt_sec);
        if !self.power_on || !self.run_state.is_running() {
            return;
        }
        let total = (dt_sec as f64) * CLOCK_HZ_8086 + self.subcycle_accum;
        let budget = total.floor() as u64;
        self.subcycle_accum = total - (budget as f64);

        let mut ran: u64 = 0;
        let mut halted_by_event = false;
        let mut fault_msg: Option<String> = None;

        {
            let mut bus = BusBridge86 {
                ppi_cs1: &mut self.ppi_cs1,
                ppi_cs2: &mut self.ppi_cs2,
                fnd1: &mut self.fnd1,
                lcd: &mut self.lcd,
                dot_matrix: &mut self.dot_matrix,
                stepper: &mut self.stepper,
                adc: &mut self.adc,
                speaker: &mut self.speaker,
                cable_p3: self.cable_p3_led_7seg,
                cable_cs1: self.cable_dot_adc,
                halted_event: None,
            };

            while ran < budget {
                if ran > 0 && self.breakpoints.has_addr(self.cpu.ip) {
                    self.run_state = RunState::Paused;
                    self.terminal_lines.push(format!(
                        "Breakpoint hit at {:04X}:{:04X}",
                        self.cpu.cs, self.cpu.ip
                    ));
                    return;
                }
                if self.mode == KitMode::Kit
                    && (0..4u16)
                        .all(|k| self.cpu.read8(self.cpu.cs, self.cpu.ip.wrapping_add(k)) == 0x00)
                {
                    self.terminal_lines.push(format!(
                        "KIT Monitor return (end of code) at {:04X}:{:04X}",
                        self.cpu.cs, self.cpu.ip
                    ));
                    halted_by_event = true;
                    break;
                }
                match self.cpu.step(&mut bus) {
                    Ok(c) => {
                        ran += c as u64;
                        if let Some(msg) = bus.halted_event.take() {
                            self.terminal_lines.push(msg);
                            halted_by_event = true;
                            break;
                        }
                        if self.breakpoints.has_addr(self.cpu.ip) {
                            self.run_state = RunState::Paused;
                            self.terminal_lines.push(format!(
                                "Breakpoint hit at {:04X}:{:04X}",
                                self.cpu.cs, self.cpu.ip
                            ));
                            return;
                        }
                    }
                    Err(e) => {
                        fault_msg = Some(e);
                        break;
                    }
                }
            }
        }

        if halted_by_event {
            self.run_state = RunState::MonitorWaiting;
            self.monitor_state = MonitorState8086::HaltedRegView;
            self.refresh_monitor_lcd();
        } else if let Some(e) = fault_msg {
            self.run_state = RunState::Fault(e.clone());
            self.monitor_state = MonitorState8086::ReadyPrompt;
            self.lcd.set_lines("8086 CPU FAULT!", &e);
            self.terminal_lines.push(format!("8086 Fault: {}", e));
        }
    }

    pub fn exec_terminal_cmd(&mut self, raw: &str) {
        let cmd = raw.trim();
        if cmd.is_empty() {
            return;
        }
        self.terminal_lines.push(format!("MDA-8086> {}", cmd));
        let mut parts = cmd.split_whitespace();
        let verb = parts.next().unwrap_or("").to_ascii_uppercase();
        match verb.as_str() {
            "G" => {
                if self.mode == KitMode::Kit {
                    self.set_mode(KitMode::Pc);
                    self.terminal_lines.push(
                        "[Auto] Switched MDA-8086 from KIT mode to PC (Serial Monitor) mode."
                            .to_string(),
                    );
                }
                if let Some(a_s) = parts.next() {
                    if let Ok(a) = u16::from_str_radix(a_s.trim_end_matches(['H', 'h']), 16) {
                        self.cpu.ip = a;
                    }
                }
                self.cpu.halted = false;
                self.run_state = RunState::Running;
                self.monitor_state = MonitorState8086::Running;
                self.terminal_lines.push(format!(
                    "Running from {:04X}:{:04X}...",
                    self.cpu.cs, self.cpu.ip
                ));
            }
            "T" => {
                let count = parts
                    .next()
                    .and_then(|s| s.parse::<usize>().ok())
                    .unwrap_or(1)
                    .clamp(1, 32);
                for _ in 0..count {
                    self.step_one();
                }
                self.terminal_lines.push(format!(
                    "AX={:04X} BX={:04X} CX={:04X} DX={:04X} SP={:04X} IP={:04X} FL={:04X}",
                    self.cpu.ax,
                    self.cpu.bx,
                    self.cpu.cx,
                    self.cpu.dx,
                    self.cpu.sp,
                    self.cpu.ip,
                    self.cpu.flags
                ));
            }
            "R" => {
                if let (Some(reg_s), Some(val_s)) = (parts.next(), parts.next()) {
                    if let Ok(v) = u16::from_str_radix(val_s.trim_end_matches(['H', 'h']), 16) {
                        match reg_s.to_ascii_uppercase().as_str() {
                            "AX" => self.cpu.ax = v,
                            "BX" => self.cpu.bx = v,
                            "CX" => self.cpu.cx = v,
                            "DX" => self.cpu.dx = v,
                            "SI" => self.cpu.si = v,
                            "DI" => self.cpu.di = v,
                            "SP" => self.cpu.sp = v,
                            "BP" => self.cpu.bp = v,
                            "IP" => self.cpu.ip = v,
                            _ => {}
                        }
                    }
                }
                self.terminal_lines.push(format!(
                    "AX={:04X} BX={:04X} CX={:04X} DX={:04X} SI={:04X} DI={:04X} SP={:04X} IP={:04X} FL={:04X}",
                    self.cpu.ax,
                    self.cpu.bx,
                    self.cpu.cx,
                    self.cpu.dx,
                    self.cpu.si,
                    self.cpu.di,
                    self.cpu.sp,
                    self.cpu.ip,
                    self.cpu.flags
                ));
            }
            "D" => {
                let start = parts
                    .next()
                    .and_then(|s| u16::from_str_radix(s.trim_end_matches(['H', 'h']), 16).ok())
                    .unwrap_or(self.edit_addr);
                for row in 0..4u16 {
                    let base = start.wrapping_add(row * 16);
                    let mut hex = String::new();
                    for c in 0..16u16 {
                        hex.push_str(&format!("{:02X} ", self.cpu.read8(self.cpu.cs, base.wrapping_add(c))));
                    }
                    self.terminal_lines
                        .push(format!("{:04X}:{:04X}  {}", self.cpu.cs, base, hex));
                }
            }
            "E" => {
                if let (Some(a_s), Some(v_s)) = (parts.next(), parts.next()) {
                    if let (Ok(a), Ok(v)) = (
                        u16::from_str_radix(a_s.trim_end_matches(['H', 'h']), 16),
                        u8::from_str_radix(v_s.trim_end_matches(['H', 'h']), 16),
                    ) {
                        self.cpu.write8(self.cpu.cs, a, v);
                        self.ram_written = true;
                        self.terminal_lines
                            .push(format!("Wrote {:02X}H -> {:04X}:{:04X}", v, self.cpu.cs, a));
                    }
                }
            }
            "CLS" => self.terminal_lines.clear(),
            _ => {
                self.terminal_lines.push(
                    "Commands: G [addr] | T [n] | R [reg val] | D [addr] | E addr val | CLS"
                        .to_string(),
                );
            }
        }
    }
}
