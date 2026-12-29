use super::assembler::{assemble_8051, Assemble8051Result};
use super::{Bus8051, Cpu8051, MACHINE_CYCLE_HZ_8051, SFR_P1};
use crate::sim::peripherals::{Adc0804, DcMotorSystem, DotMatrix8x8, Lcd16x2, StepperMotor};
use crate::sim::ppi8255::Ppi8255;
use crate::sim::{BreakpointSet, KitMode, RunState, SpeakerTracker};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key8051 {
    Res,
    Ad,
    Da,
    Plus,
    Minus,
    Go,
    Stp,
    Int,
    T0,
    Hex(u8),
}

impl Key8051 {
    pub fn label(self) -> &'static str {
        match self {
            Key8051::Res => "RES",
            Key8051::Ad => "AD",
            Key8051::Da => "DA",
            Key8051::Plus => "+",
            Key8051::Minus => "-",
            Key8051::Go => "GO",
            Key8051::Stp => "STP",
            Key8051::Int => "INT",
            Key8051::T0 => "T0",
            Key8051::Hex(n) => match n {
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
pub enum MonitorState8051 {
    PowerOnBanner,
    ReadyPrompt,
    AddrEntry { first_hex: bool },
    DataEntry { first_hex: bool },
    Stepping,
    RunningProgram,
    RegView,
}

#[derive(Debug, Clone)]
pub struct Mda8051Kit {
    pub cpu: Cpu8051,
    pub lcd: Lcd16x2,
    pub ppi_lcd: Ppi8255,
    pub ppi_dot: Ppi8255,
    pub dot_matrix: DotMatrix8x8,
    pub dc_motor: DcMotorSystem,
    pub stepper: StepperMotor,
    pub adc: Adc0804,
    pub speaker: SpeakerTracker,
    pub dip_switches: [bool; 4], // DIP1 switches 1..4 (true = ON / pulled LOW)
    pub power_on: bool,
    pub mode: KitMode,
    pub cable_ja_jb: bool,      // I/O Port (DIP + LED2..LED5 on P1)
    pub cable_jb_jc: bool,      // DAC0800 & DC Motor on P1
    pub cable_jd_stepper: bool, // Stepper Motor on P1/8255
    pub switch_p0_12v: bool,
    pub switch_p1_12v: bool,
    pub monitor_state: MonitorState8051,
    pub edit_addr: u16,
    pub entry_addr: u16,
    pub edit_addr_initialized: bool,
    pub ram_written: bool,
    pub run_state: RunState,
    pub breakpoints: BreakpointSet,
    pub last_asm: Option<Assemble8051Result>,
    pub terminal_lines: Vec<String>,
    pub pending_t0_pulses: u32,
    pub subcycle_accum: f64,
    pub manual_leds_latch: u8,
}

impl Default for Mda8051Kit {
    fn default() -> Self {
        let mut kit = Self {
            cpu: Cpu8051::default(),
            lcd: Lcd16x2::default(),
            ppi_lcd: Ppi8255::new("8255A-LCD/Writer (C008H-C00BH)"),
            ppi_dot: Ppi8255::new("8255A-DotMatrix (C014H-C017H)"),
            dot_matrix: DotMatrix8x8::default(),
            dc_motor: DcMotorSystem::default(),
            stepper: StepperMotor::default(),
            adc: Adc0804::default(),
            speaker: SpeakerTracker::default(),
            dip_switches: [false; 4],
            power_on: true,
            mode: KitMode::Pc,
            cable_ja_jb: true,
            cable_jb_jc: false,
            cable_jd_stepper: false,
            switch_p0_12v: true,
            switch_p1_12v: true,
            monitor_state: MonitorState8051::PowerOnBanner,
            edit_addr: 0x2000,
            entry_addr: 0x2000,
            edit_addr_initialized: false,
            ram_written: false,
            run_state: RunState::Stopped,
            breakpoints: BreakpointSet::default(),
            last_asm: None,
            terminal_lines: vec![
                "MDA-WinEMS51 VER 6.1 Monitor Ready.".to_string(),
                "Type HELP for Serial Monitor commands, or switch P1 to KIT for manual keypad."
                    .to_string(),
            ],
            pending_t0_pulses: 0,
            subcycle_accum: 0.0,
            manual_leds_latch: 0xFF,
        };
        kit.sync_power_flags();
        kit
    }
}

struct BusBridge<'a> {
    ppi_lcd: &'a mut Ppi8255,
    ppi_dot: &'a mut Ppi8255,
    dot_matrix: &'a mut DotMatrix8x8,
    dc_motor: &'a mut DcMotorSystem,
    stepper: &'a mut StepperMotor,
    adc: &'a mut Adc0804,
    speaker: &'a mut SpeakerTracker,
    lcd: &'a mut Lcd16x2,
    dip_switches: [bool; 4],
    cable_ja_jb: bool,
    cable_jb_jc: bool,
    cable_jd_stepper: bool,
    monitor_returned: bool,
}

impl<'a> Bus8051 for BusBridge<'a> {
    fn read_p0_pins(&self) -> u8 {
        0xFF
    }

    fn read_p1_pins(&self) -> u8 {
        if self.cable_ja_jb {
            let mut pins = 0xFFu8;
            // DIP1 switches 1..4 pull P1.4..P1.7 LOW when ON
            for (i, &on) in self.dip_switches.iter().enumerate() {
                if on {
                    pins &= !(1 << (4 + i));
                }
            }
            pins
        } else {
            0xFF
        }
    }

    fn read_p2_pins(&self) -> u8 {
        0xFF
    }

    fn read_p3_pins(&self) -> u8 {
        0xFF
    }

    fn on_port_write(&mut self, port: u8, latch_val: u8) {
        if port == 1 {
            if self.cable_jb_jc {
                self.dc_motor.dac_value = latch_val;
            }
            if self.cable_jd_stepper {
                self.stepper.drive_nibble(latch_val & 0x0F);
            }
        }
    }

    fn read_xdata(&mut self, addr: u16, xram: &[u8]) -> u8 {
        match addr {
            0xC008..=0xC00B => self.ppi_lcd.read_port((addr & 0x03) as u8),
            0xC014..=0xC017 => self.ppi_dot.read_port((addr & 0x03) as u8),
            0xC018..=0xC01B => self.adc.read(),
            _ => xram[addr as usize],
        }
    }

    fn write_xdata(&mut self, addr: u16, val: u8, xram: &mut [u8], cycle: u64) {
        match addr {
            0xC008..=0xC00B => self.ppi_lcd.write_port((addr & 0x03) as u8, val),
            0xC010..=0xC013 => {
                self.speaker
                    .record_write(val, cycle, MACHINE_CYCLE_HZ_8051, true);
            }
            0xC014..=0xC017 => {
                self.ppi_dot.write_port((addr & 0x03) as u8, val);
                // Refresh 8x8 Dot Matrix: Port A = Row/Anode, Port B/C = Column scan
                let row = self.ppi_dot.effective_a();
                let col = if !self.ppi_dot.port_b_is_input() {
                    self.ppi_dot.effective_b()
                } else {
                    self.ppi_dot.effective_c()
                };
                self.dot_matrix.drive(row, col, false, true);
            }
            0xC018..=0xC01B => {
                self.adc.start_conversion();
            }
            _ => {
                xram[addr as usize] = val;
            }
        }
    }

    fn on_monitor_return(&mut self, _cpu: &Cpu8051) {
        self.monitor_returned = true;
    }

    fn on_lcd_clear(&mut self) {
        self.lcd.clear();
    }

    fn on_lcd_command(&mut self, cmd: u8) {
        self.lcd.command(cmd);
    }

    fn on_lcd_char(&mut self, ch: u8) {
        self.lcd.write_char(ch);
    }
}

impl Mda8051Kit {
    pub fn sync_power_flags(&mut self) {
        self.dc_motor.power_12v = self.power_on && self.switch_p0_12v && self.switch_p1_12v;
        self.dc_motor.connected = self.power_on && self.cable_jb_jc;
    }

    pub fn set_power(&mut self, on: bool) {
        self.power_on = on;
        self.sync_power_flags();
        if on {
            self.cpu.reset(0x50);
            self.lcd.display_on = true;
            self.set_mode_lcd_banner();
            self.run_state = RunState::MonitorWaiting;
        } else {
            self.lcd.clear();
            self.lcd.display_on = false;
            self.dot_matrix.reset();
            self.dc_motor.reset();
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
        if self.mode == KitMode::Kit {
            self.lcd.set_lines("8051 > input ?", "-");
            self.monitor_state = MonitorState8051::ReadyPrompt;
        } else {
            self.lcd.set_lines("MDA-WinEMS51", "WWW.MIDASEG.COM");
            self.monitor_state = MonitorState8051::PowerOnBanner;
        }
    }

    pub fn hard_reset(&mut self) {
        self.cpu.warm_reset(0x50);
        self.ppi_lcd.reset();
        self.ppi_dot.reset();
        self.dot_matrix.reset();
        self.dc_motor.reset();
        self.stepper.reset();
        self.speaker.reset();
        self.pending_t0_pulses = 0;
        self.subcycle_accum = 0.0;
        self.edit_addr_initialized = false;
        self.edit_addr = 0x2000;
        self.entry_addr = 0x2000;
        self.sync_power_flags();
        if self.power_on {
            self.lcd.display_on = true;
            self.set_mode_lcd_banner();
            self.run_state = RunState::MonitorWaiting;
        }
    }

    /// LED2..LED5 (indices 0..3) are wired to P1.0..P1.3 active-low when JA<->JB is connected.
    pub fn led_states(&self) -> [bool; 4] {
        if !self.power_on || !self.cable_ja_jb {
            return [false; 4];
        }
        let p1 = self.cpu.read_sfr(SFR_P1);
        [
            (p1 & 0x01) == 0, // LED2 -> P1.0
            (p1 & 0x02) == 0, // LED3 -> P1.1
            (p1 & 0x04) == 0, // LED4 -> P1.2
            (p1 & 0x08) == 0, // LED5 -> P1.3
        ]
    }

    fn read_mem_for_monitor(&self, addr: u16) -> u8 {
        if addr < 0x80 {
            self.cpu.iram[addr as usize]
        } else {
            self.cpu.xram[addr as usize]
        }
    }

    fn write_mem_for_monitor(&mut self, addr: u16, val: u8) {
        if addr < 0x80 {
            self.cpu.iram[addr as usize] = val;
        } else {
            self.cpu.xram[addr as usize] = val;
        }
    }

    fn refresh_addr_data_lcd(&mut self) {
        let val = self.read_mem_for_monitor(self.edit_addr);
        let l1 = "Addr.     Data";
        let l2 = match self.monitor_state {
            MonitorState8051::AddrEntry { .. } => format!("{:04X}_     {:02X}", self.edit_addr, val),
            MonitorState8051::DataEntry { .. } => format!("{:04X}      {:02X}_", self.edit_addr, val),
            _ => format!("{:04X}      {:02X}", self.edit_addr, val),
        };
        self.lcd.set_lines(l1, &l2);
    }

    fn show_registers_on_lcd(&mut self) {
        let a = self.cpu.acc();
        let b = self.cpu.b_reg();
        let psw = self.cpu.psw();
        let sp = self.cpu.sp();
        let dptr = self.cpu.dptr();
        let l1 = format!("A={:02X} B={:02X} PSW={:02X}", a, b, psw);
        let l2 = format!("SP={:02X} DPTR={:04X}", sp, dptr);
        self.lcd.set_lines(&l1, &l2);
    }

    pub fn press_key(&mut self, key: Key8051) {
        if !self.power_on {
            return;
        }
        match key {
            Key8051::Res => {
                // Warm reset preserves IRAM (Exp 01 Example 02) & XRAM while resetting SFRs/PC
                self.cpu.warm_reset(0x50);
                self.dc_motor.reset();
                self.dot_matrix.reset();
                self.speaker.reset();
                self.edit_addr = 0x2000;
                self.entry_addr = 0x2000;
                self.edit_addr_initialized = false;
                self.run_state = RunState::MonitorWaiting;
                self.lcd.display_on = true;
                self.set_mode_lcd_banner();
                return;
            }
            Key8051::Int => {
                self.cpu.pulse_int0();
                return;
            }
            Key8051::T0 => {
                self.pending_t0_pulses += 1;
                return;
            }
            _ => {}
        }

        if self.mode != KitMode::Kit {
            self.terminal_lines.push(
                "[Note] Switch P1 jumper to KIT to operate keypad in Machine Code Mode."
                    .to_string(),
            );
            return;
        }

        match key {
            Key8051::Ad => {
                if !self.edit_addr_initialized {
                    self.edit_addr = 0x2000;
                    self.edit_addr_initialized = true;
                }
                self.entry_addr = self.edit_addr;
                self.monitor_state = MonitorState8051::AddrEntry { first_hex: true };
                self.run_state = RunState::MonitorWaiting;
                self.refresh_addr_data_lcd();
            }
            Key8051::Da => {
                self.edit_addr_initialized = true;
                if !matches!(self.monitor_state, MonitorState8051::DataEntry { .. }) {
                    self.entry_addr = self.edit_addr;
                }
                self.monitor_state = MonitorState8051::DataEntry { first_hex: true };
                self.run_state = RunState::MonitorWaiting;
                self.refresh_addr_data_lcd();
            }
            Key8051::Plus => {
                self.edit_addr = self.edit_addr.wrapping_add(1);
                self.edit_addr_initialized = true;
                self.monitor_state = MonitorState8051::DataEntry { first_hex: true };
                self.refresh_addr_data_lcd();
            }
            Key8051::Minus => {
                self.edit_addr = self.edit_addr.wrapping_sub(1);
                self.edit_addr_initialized = true;
                self.monitor_state = MonitorState8051::DataEntry { first_hex: true };
                self.refresh_addr_data_lcd();
            }
            Key8051::Hex(n) => match self.monitor_state {
                MonitorState8051::AddrEntry { first_hex } => {
                    if first_hex {
                        self.edit_addr = n as u16;
                    } else {
                        self.edit_addr = (self.edit_addr << 4) | (n as u16);
                    }
                    self.entry_addr = self.edit_addr;
                    self.monitor_state = MonitorState8051::AddrEntry { first_hex: false };
                    self.refresh_addr_data_lcd();
                }
                MonitorState8051::DataEntry { first_hex } => {
                    let cur = self.read_mem_for_monitor(self.edit_addr);
                    let next = if first_hex {
                        n
                    } else {
                        (cur << 4) | (n & 0x0F)
                    };
                    self.write_mem_for_monitor(self.edit_addr, next);
                    self.ram_written = true;
                    self.monitor_state = MonitorState8051::DataEntry { first_hex: false };
                    self.refresh_addr_data_lcd();
                }
                MonitorState8051::ReadyPrompt
                | MonitorState8051::PowerOnBanner
                | MonitorState8051::RegView
                | MonitorState8051::Stepping => {
                    self.lcd.set_lines("8051 > input ?", "Press AD or DA");
                }
                MonitorState8051::RunningProgram => {}
            },
            Key8051::Go => {
                if !self.ram_written {
                    self.lcd.set_lines("No code in RAM!", "Use AD/DA or Run");
                    self.terminal_lines.push(format!(
                        "[KIT] No machine code at {:04X}H. Enter opcodes with AD/DA, or click Run to execute editor code in PC mode.",
                        self.entry_addr
                    ));
                    self.run_state = RunState::MonitorWaiting;
                    return;
                }
                if !matches!(self.monitor_state, MonitorState8051::Stepping) {
                    self.cpu.pc = self.entry_addr;
                }
                self.monitor_state = MonitorState8051::RunningProgram;
                self.run_state = RunState::Running;
                self.lcd
                    .set_lines("Running 8051...", &format!("PC={:04X}H", self.cpu.pc));
            }
            Key8051::Stp => {
                if !self.ram_written {
                    self.lcd.set_lines("No code in RAM!", "Use AD/DA or Run");
                    self.terminal_lines.push(format!(
                        "[KIT] No machine code at {:04X}H. Enter opcodes with AD/DA, or click Step in PC mode.",
                        self.entry_addr
                    ));
                    self.run_state = RunState::MonitorWaiting;
                    return;
                }
                if !matches!(
                    self.monitor_state,
                    MonitorState8051::RunningProgram | MonitorState8051::Stepping
                ) {
                    self.cpu.pc = self.entry_addr;
                }
                self.step_one();
                if matches!(self.run_state, RunState::Paused | RunState::Stopped) {
                    self.monitor_state = MonitorState8051::Stepping;
                    self.show_registers_on_lcd();
                }
            }
            Key8051::Res | Key8051::Int | Key8051::T0 => {}
        }
    }

    pub fn assemble_and_load(&mut self, source: &str) -> Assemble8051Result {
        let res = assemble_8051(source);
        if res.ok() {
            self.cpu.reset(0x50);
            self.cpu.clear_xram();
            for (&addr, &b) in &res.bytes {
                self.cpu.xram[addr as usize] = b;
            }
            self.cpu.pc = res.entry;
            self.edit_addr = res.entry;
            self.entry_addr = res.entry;
            self.edit_addr_initialized = true;
            self.ram_written = true;
            self.breakpoints
                .set_mapping(res.line_to_addr.clone(), res.addr_to_line.clone());
            self.run_state = RunState::Paused;
            self.terminal_lines.push(format!(
                "AL: Assembled {} bytes (origin {:04X}H, entry {:04X}H). Ready.",
                res.bytes.len(),
                res.origin,
                res.entry
            ));
            if self.power_on {
                self.lcd.display_on = true;
                self.lcd
                    .set_lines("Loaded OK!", &format!("ORG={:04X}H", res.origin));
            }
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
        self.sync_power_flags();
        let monitor_returned;
        let step_res = {
            let mut bus = BusBridge {
                ppi_lcd: &mut self.ppi_lcd,
                ppi_dot: &mut self.ppi_dot,
                dot_matrix: &mut self.dot_matrix,
                dc_motor: &mut self.dc_motor,
                stepper: &mut self.stepper,
                adc: &mut self.adc,
                speaker: &mut self.speaker,
                lcd: &mut self.lcd,
                dip_switches: self.dip_switches,
                cable_ja_jb: self.cable_ja_jb,
                cable_jb_jc: self.cable_jb_jc,
                cable_jd_stepper: self.cable_jd_stepper,
                monitor_returned: false,
            };
            let r = self.cpu.step(&mut bus);
            monitor_returned = bus.monitor_returned;
            r
        };

        match step_res {
            Ok(cyc) => {
                let dt = (cyc as f32) / (MACHINE_CYCLE_HZ_8051 as f32);
                let motor_pulses = self.dc_motor.step(dt);
                let t0_total = motor_pulses + self.pending_t0_pulses;
                self.pending_t0_pulses = 0;
                self.cpu.tick_timers(cyc, t0_total, 0);

                if monitor_returned {
                    self.show_registers_on_lcd();
                    self.monitor_state = MonitorState8051::RegView;
                    self.run_state = RunState::MonitorWaiting;
                    self.terminal_lines.push(format!(
                        "Monitor return (8028H): A={:02X} B={:02X} PSW={:02X} SP={:02X} DPTR={:04X}",
                        self.cpu.acc(),
                        self.cpu.b_reg(),
                        self.cpu.psw(),
                        self.cpu.sp(),
                        self.cpu.dptr()
                    ));
                } else {
                    self.run_state = RunState::Paused;
                }
            }
            Err(err) => {
                self.run_state = RunState::Fault(err.clone());
                self.lcd.set_lines("8051 CPU FAULT!", &err);
                self.terminal_lines.push(format!("CPU Fault: {}", err));
            }
        }
    }

    /// Advance simulation by `dt_sec` real/scaled seconds.
    pub fn tick(&mut self, dt_sec: f32) {
        self.dot_matrix.decay(dt_sec);
        self.speaker.decay(dt_sec);
        if !self.power_on || !self.run_state.is_running() {
            return;
        }
        self.sync_power_flags();

        // Advance CPU and motor in fine sub-slices (~0.25 ms each) for accurate timer/encoder coupling
        let total_cycles = (dt_sec as f64) * MACHINE_CYCLE_HZ_8051 + self.subcycle_accum;
        let target_cycles = total_cycles.floor() as u64;
        self.subcycle_accum = total_cycles - (target_cycles as f64);

        let slice_cycles: u64 = 240; // ~260 us per slice
        let mut done: u64 = 0;

        while done < target_cycles && self.run_state.is_running() {
            let chunk = slice_cycles.min(target_cycles - done);
            let mut ran: u64 = 0;

            while ran < chunk && self.run_state.is_running() {
                // Skip breakpoint check on the very first step if paused directly at breakpoint
                if ran > 0 && self.breakpoints.has_addr(self.cpu.pc) {
                    self.run_state = RunState::Paused;
                    self.terminal_lines
                        .push(format!("Breakpoint hit at {:04X}H", self.cpu.pc));
                    return;
                }
                if self.mode == KitMode::Kit && self.cpu.pc < 0x7FF8 {
                    let pc = self.cpu.pc as usize;
                    let blank_ff = (0..8).all(|k| self.cpu.xram[pc + k] == 0xFF);
                    let blank_00 = (0..8).all(|k| self.cpu.xram[pc + k] == 0x00);
                    if blank_ff || blank_00 {
                        self.show_registers_on_lcd();
                        self.monitor_state = MonitorState8051::RegView;
                        self.run_state = RunState::MonitorWaiting;
                        self.terminal_lines.push(format!(
                            "KIT Monitor return (end of code at {:04X}H): A={:02X} B={:02X} PSW={:02X} SP={:02X}",
                            self.cpu.pc,
                            self.cpu.acc(),
                            self.cpu.b_reg(),
                            self.cpu.psw(),
                            self.cpu.sp()
                        ));
                        return;
                    }
                }
                let monitor_returned;
                let step_res = {
                    let mut bus = BusBridge {
                        ppi_lcd: &mut self.ppi_lcd,
                        ppi_dot: &mut self.ppi_dot,
                        dot_matrix: &mut self.dot_matrix,
                        dc_motor: &mut self.dc_motor,
                        stepper: &mut self.stepper,
                        adc: &mut self.adc,
                        speaker: &mut self.speaker,
                        lcd: &mut self.lcd,
                        dip_switches: self.dip_switches,
                        cable_ja_jb: self.cable_ja_jb,
                        cable_jb_jc: self.cable_jb_jc,
                        cable_jd_stepper: self.cable_jd_stepper,
                        monitor_returned: false,
                    };
                    let r = self.cpu.step(&mut bus);
                    monitor_returned = bus.monitor_returned;
                    r
                };

                match step_res {
                    Ok(c) => {
                        ran += c as u64;
                        self.cpu.tick_timers(c, 0, 0);
                        if monitor_returned {
                            self.show_registers_on_lcd();
                            self.monitor_state = MonitorState8051::RegView;
                            self.run_state = RunState::MonitorWaiting;
                            self.terminal_lines.push(format!(
                                "Program finished (Monitor {:04X}H): A={:02X} B={:02X} PSW={:02X} SP={:02X}",
                                self.cpu.pc,
                                self.cpu.acc(),
                                self.cpu.b_reg(),
                                self.cpu.psw(),
                                self.cpu.sp()
                            ));
                            return;
                        }
                        if self.breakpoints.has_addr(self.cpu.pc) {
                            self.run_state = RunState::Paused;
                            self.terminal_lines
                                .push(format!("Breakpoint hit at {:04X}H", self.cpu.pc));
                            return;
                        }
                    }
                    Err(e) => {
                        self.run_state = RunState::Fault(e.clone());
                        self.lcd.set_lines("8051 CPU FAULT!", &e);
                        self.terminal_lines.push(format!("CPU Fault: {}", e));
                        return;
                    }
                }
            }

            let dt_slice = (ran as f32) / (MACHINE_CYCLE_HZ_8051 as f32);
            let pulses = self.dc_motor.step(dt_slice);
            let total_t0 = pulses + self.pending_t0_pulses;
            self.pending_t0_pulses = 0;
            if total_t0 > 0 {
                self.cpu.tick_timers(0, total_t0, 0);
            }
            done += ran;
        }
    }

    pub fn exec_terminal_cmd(&mut self, raw: &str) {
        let cmd = raw.trim();
        if cmd.is_empty() {
            return;
        }
        self.terminal_lines.push(format!("8051> {}", cmd));
        let mut parts = cmd.split_whitespace();
        let verb = parts.next().unwrap_or("").to_ascii_uppercase();
        match verb.as_str() {
            "G" => {
                if self.mode == KitMode::Kit {
                    self.set_mode(KitMode::Pc);
                    self.terminal_lines.push(
                        "[Auto] Switched MDA-8051 from KIT mode to PC (Serial Monitor) mode."
                            .to_string(),
                    );
                }
                if let Some(addr_s) = parts.next() {
                    if let Ok(a) = u16::from_str_radix(addr_s.trim_end_matches(['H', 'h']), 16) {
                        self.cpu.pc = a;
                    }
                }
                self.run_state = RunState::Running;
                self.terminal_lines
                    .push(format!("Executing from {:04X}H...", self.cpu.pc));
            }
            "T" => {
                self.step_one();
                self.terminal_lines.push(format!(
                    "PC={:04X} A={:02X} B={:02X} PSW={:02X} SP={:02X} DPTR={:04X} P1={:02X}",
                    self.cpu.pc,
                    self.cpu.acc(),
                    self.cpu.b_reg(),
                    self.cpu.psw(),
                    self.cpu.sp(),
                    self.cpu.dptr(),
                    self.cpu.read_sfr(SFR_P1)
                ));
            }
            "R" => {
                self.terminal_lines.push(format!(
                    "PC={:04X} A={:02X} B={:02X} PSW={:02X} SP={:02X} DPTR={:04X} P1={:02X}",
                    self.cpu.pc,
                    self.cpu.acc(),
                    self.cpu.b_reg(),
                    self.cpu.psw(),
                    self.cpu.sp(),
                    self.cpu.dptr(),
                    self.cpu.read_sfr(SFR_P1)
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
                        let v = self.read_mem_for_monitor(base.wrapping_add(c));
                        hex.push_str(&format!("{:02X} ", v));
                    }
                    self.terminal_lines.push(format!("{:04X}: {}", base, hex));
                }
            }
            "E" => {
                if let (Some(a_s), Some(v_s)) = (parts.next(), parts.next()) {
                    if let (Ok(a), Ok(v)) = (
                        u16::from_str_radix(a_s.trim_end_matches(['H', 'h']), 16),
                        u8::from_str_radix(v_s.trim_end_matches(['H', 'h']), 16),
                    ) {
                        self.write_mem_for_monitor(a, v);
                        self.ram_written = true;
                        self.terminal_lines
                            .push(format!("Wrote {:02X}H -> {:04X}H", v, a));
                    }
                }
            }
            "CLS" => self.terminal_lines.clear(),
            _ => {
                self.terminal_lines.push(
                    "Commands: G [addr] | T (trace) | R (regs) | D [addr] | E addr val | CLS"
                        .to_string(),
                );
            }
        }
    }
}
