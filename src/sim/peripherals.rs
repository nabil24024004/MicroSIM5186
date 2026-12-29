/// Shared hardware peripherals: 16x2 LCD, 7-Segment, 8x8 Dot Matrix,
/// DAC0800 + Closed-Loop DC Motor + Encoder, Stepper Motor, and ADC0804.

#[derive(Debug, Clone)]
pub struct Lcd16x2 {
    pub ddram: [[u8; 40]; 2],
    pub cursor_row: u8,
    pub cursor_col: u8,
    pub display_on: bool,
    pub cursor_on: bool,
    pub cursor_blink: bool,
    /// Full chronological log of printable characters written since last reset/clear
    pub char_history: String,
}

impl Default for Lcd16x2 {
    fn default() -> Self {
        let mut lcd = Self {
            ddram: [[b' '; 40]; 2],
            cursor_row: 0,
            cursor_col: 0,
            display_on: true,
            cursor_on: false,
            cursor_blink: false,
            char_history: String::new(),
        };
        lcd.set_lines("MDA-WinEMS51", "WWW.MIDASEG.COM");
        lcd
    }
}

impl Lcd16x2 {
    pub fn clear(&mut self) {
        self.ddram = [[b' '; 40]; 2];
        self.cursor_row = 0;
        self.cursor_col = 0;
    }

    pub fn set_lines(&mut self, line1: &str, line2: &str) {
        self.clear();
        for (i, b) in line1.bytes().take(16).enumerate() {
            self.ddram[0][i] = if (0x20..=0x7E).contains(&b) { b } else { b' ' };
        }
        for (i, b) in line2.bytes().take(16).enumerate() {
            self.ddram[1][i] = if (0x20..=0x7E).contains(&b) { b } else { b' ' };
        }
    }

    pub fn command(&mut self, cmd: u8) {
        if cmd == 0x01 {
            self.clear();
        } else if cmd == 0x02 || cmd == 0x03 {
            self.cursor_row = 0;
            self.cursor_col = 0;
        } else if (0x08..=0x0F).contains(&cmd) {
            self.display_on = (cmd & 0x04) != 0;
            self.cursor_on = (cmd & 0x02) != 0;
            self.cursor_blink = (cmd & 0x01) != 0;
        } else if cmd & 0x80 != 0 {
            let addr = cmd & 0x7F;
            if addr < 0x40 {
                self.cursor_row = 0;
                self.cursor_col = addr.min(39);
            } else {
                self.cursor_row = 1;
                self.cursor_col = (addr - 0x40).min(39);
            }
        }
    }

    pub fn write_char(&mut self, ch: u8) {
        let printable = if (0x20..=0x7E).contains(&ch) { ch } else { b' ' };
        let r = (self.cursor_row as usize).min(1);
        let c = self.cursor_col as usize;
        if c < 40 {
            self.ddram[r][c] = printable;
        }
        self.char_history.push(printable as char);
        if self.char_history.len() > 4096 {
            let drain_len = self.char_history.len() - 2048;
            self.char_history.drain(..drain_len);
        }
        if self.cursor_col < 39 {
            self.cursor_col += 1;
        }
    }

    pub fn write_str(&mut self, s: &str) {
        for b in s.bytes() {
            self.write_char(b);
        }
    }

    pub fn line_string(&self, row: usize) -> String {
        let r = row.min(1);
        String::from_utf8_lossy(&self.ddram[r][..16]).to_string()
    }
}

/// Common-Anode 7-Segment Display (active-low: bit 0=a, 1=b, 2=c, 3=d, 4=e, 5=f, 6=g, 7=dp).
#[derive(Debug, Clone)]
pub struct SevenSegDisplay {
    pub raw_ca: u8,
}

impl Default for SevenSegDisplay {
    fn default() -> Self {
        Self { raw_ca: 0xFF }
    }
}

impl SevenSegDisplay {
    pub fn reset(&mut self) {
        self.raw_ca = 0xFF;
    }

    pub fn set_ca(&mut self, val: u8) {
        self.raw_ca = val;
    }

    /// Returns true if segment `bit` (0=a..6=g, 7=dp) is illuminated.
    pub fn segment_lit(&self, bit: u8) -> bool {
        (self.raw_ca >> (bit & 7)) & 1 == 0
    }

    /// Decode common-anode pattern into human-readable character when recognizable.
    pub fn decoded_char(&self) -> Option<char> {
        let mask = self.raw_ca & 0x7F; // ignore dp
        match mask {
            0x40 => Some('0'), // 0xC0 & 0x7F
            0x79 => Some('1'), // 0xF9 & 0x7F
            0x24 => Some('2'), // 0xA4 & 0x7F
            0x30 => Some('3'), // 0xB0 & 0x7F
            0x19 => Some('4'), // 0x99 & 0x7F
            0x12 => Some('5'), // 0x92 & 0x7F
            0x02 => Some('6'),        // 0x82
            0x78 | 0x58 => Some('7'), // 0xF8 / 0xD8
            0x00 => Some('8'),        // 0x80 / 0x00
            0x10 | 0x18 => Some('9'), // 0x90 / 0x98
            0x08 => Some('A'),
            0x03 => Some('b'),
            0x46 => Some('C'),
            0x21 => Some('d'),
            0x06 => Some('E'),
            0x0E => Some('F'),
            0x7F => Some(' '),
            _ => None,
        }
    }

    /// Canonical active-low pattern (dp off, bit 7 = 1) for hex digit 0..=15.
    pub fn encode_ca_hex(digit: u8) -> u8 {
        match digit & 0x0F {
            0x0 => 0xC0,
            0x1 => 0xF9,
            0x2 => 0xA4,
            0x3 => 0xB0,
            0x4 => 0x99,
            0x5 => 0x92,
            0x6 => 0x82,
            0x7 => 0xF8,
            0x8 => 0x80,
            0x9 => 0x90,
            0xA => 0x88,
            0xB => 0x83,
            0xC => 0xC6,
            0xD => 0xA1,
            0xE => 0x86,
            0xF => 0x8E,
            _ => 0xFF,
        }
    }
}

/// 6-Digit Monitor Display used by MDA-8086 in manual keypad mode (AAAA DD).
#[derive(Debug, Clone)]
pub struct MonitorSevenSeg6 {
    pub chars: [char; 6],
    pub cursor_idx: Option<usize>,
}

impl Default for MonitorSevenSeg6 {
    fn default() -> Self {
        Self {
            chars: ['8', '0', '8', '6', ' ', ' '],
            cursor_idx: None,
        }
    }
}

impl MonitorSevenSeg6 {
    pub fn set_addr_data(&mut self, addr: u16, data: u8, cursor_on_data: bool) {
        let s = format!("{:04X}{:02X}", addr, data);
        for (i, ch) in s.chars().take(6).enumerate() {
            self.chars[i] = ch;
        }
        self.cursor_idx = Some(if cursor_on_data { 5 } else { 3 });
    }

    pub fn set_text(&mut self, txt: &str) {
        self.chars = [' '; 6];
        for (i, ch) in txt.chars().take(6).enumerate() {
            self.chars[i] = ch;
        }
        self.cursor_idx = None;
    }
}

/// 8x8 Dot Matrix Display with persistence buffer so multiplexed scans look smooth.
#[derive(Debug, Clone)]
pub struct DotMatrix8x8 {
    pub brightness: [[f32; 8]; 8],
    pub last_row: u8,
    pub last_col: u8,
}

impl Default for DotMatrix8x8 {
    fn default() -> Self {
        Self {
            brightness: [[0.0; 8]; 8],
            last_row: 0,
            last_col: 0,
        }
    }
}

impl DotMatrix8x8 {
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    /// Update matrix pixels given row byte and column byte.
    pub fn drive(&mut self, row_mask: u8, col_mask: u8, row_active_low: bool, col_active_low: bool) {
        self.last_row = row_mask;
        self.last_col = col_mask;
        for r in 0..8 {
            let r_on = ((row_mask >> r) & 1 != 0) ^ row_active_low;
            if !r_on {
                continue;
            }
            for c in 0..8 {
                let c_on = ((col_mask >> c) & 1 != 0) ^ col_active_low;
                if c_on {
                    self.brightness[r][c] = 1.0;
                }
            }
        }
    }

    pub fn decay(&mut self, dt_sec: f32) {
        let factor = (1.0 - dt_sec * 8.0).clamp(0.0, 1.0);
        for r in 0..8 {
            for c in 0..8 {
                self.brightness[r][c] *= factor;
                if self.brightness[r][c] < 0.02 {
                    self.brightness[r][c] = 0.0;
                }
            }
        }
    }

    pub fn any_lit(&self) -> bool {
        self.brightness.iter().flatten().any(|&v| v > 0.1)
    }
}

/// Closed-loop DC Motor + DAC0800 + Optical Photo-Interrupter Encoder.
///
/// Matches AAUB MDA-8051 Experiment 03:
/// - `DA_BUF` (`P1`) drives DAC0800 (`0x00..0xFF`, controller bounds `0x45..0xFF`)
/// - Optical slotted wheel emits falling-edge pulses into 8051 `T0` (`P3.4`)
/// - Timer 0 overflows every `SLOT = 14` (actually `256 - (0xFF - 14) = 15`) pulses and increments `SPD_BUF`
/// - Timer 1 overflows every 65,536 machine cycles (~71.1 ms @ 11.0592 MHz); 15 overflows = ~1.067 s control loop
#[derive(Debug, Clone)]
pub struct DcMotorSystem {
    pub dac_value: u8,
    pub analog_volts: f32,
    pub current_pps: f32,
    pub rpm: f32,
    pub angle_deg: f32,
    /// Student-adjustable mechanical brake / load torque in 0.0..=1.0
    pub load_torque: f32,
    pub slot_phase: f32,
    pub power_12v: bool,
    pub connected: bool,
    pub total_pulses: u64,
}

impl Default for DcMotorSystem {
    fn default() -> Self {
        Self {
            dac_value: 0xFF, // Idle safe state on MDA-8051 reset (P1=FFH -> mid/safe or off)
            analog_volts: 0.0,
            current_pps: 0.0,
            rpm: 0.0,
            angle_deg: 0.0,
            load_torque: 0.25,
            slot_phase: 0.0,
            power_12v: true,
            connected: false,
            total_pulses: 0,
        }
    }
}

impl DcMotorSystem {
    pub fn reset(&mut self) {
        self.dac_value = 0xFF;
        self.analog_volts = 0.0;
        self.current_pps = 0.0;
        self.rpm = 0.0;
        self.slot_phase = 0.0;
        self.total_pulses = 0;
    }

    /// Advance motor physics by `dt_sec` and return optical encoder pulses emitted to `T0`.
    pub fn step(&mut self, dt_sec: f32) -> u32 {
        if dt_sec <= 0.0 {
            return 0;
        }
        // DAC0800 + op-amp stage converts P1 byte to 0..12V drive when powered & wired
        let drive = (self.dac_value as f32) / 255.0;
        self.analog_volts = if self.connected && self.power_12v {
            drive * 12.0
        } else {
            0.0
        };

        // Note: on reset P1 defaults to 0xFF before user program starts; when powered & wired,
        // once program initializes DA_BUF (0x45..0xFF), speed tracks drive - load.
        let target_pps = if self.power_12v && self.connected {
            let effective_drive = (drive - 0.137).max(0.0);
            (effective_drive * 1650.0 - self.load_torque * 360.0).max(0.0)
        } else {
            0.0
        };

        // First-order electromechanical lag (tau = 0.18 s)
        let alpha = (dt_sec / (0.18 + dt_sec)).clamp(0.0, 1.0);
        self.current_pps += (target_pps - self.current_pps) * alpha;
        if self.current_pps < 0.5 && target_pps == 0.0 {
            self.current_pps = 0.0;
        }

        // 14 slots per revolution
        self.rpm = (self.current_pps / 14.0) * 60.0;
        let d_slots = self.current_pps * dt_sec;
        self.angle_deg = (self.angle_deg + (d_slots / 14.0) * 360.0) % 360.0;
        self.slot_phase += d_slots;
        let pulses = self.slot_phase.floor() as u32;
        self.slot_phase -= pulses as f32;
        self.total_pulses += pulses as u64;
        pulses
    }
}

/// 4-Phase Unipolar Stepper Motor (coils A, B, C, D on bits 0..3).
#[derive(Debug, Clone)]
pub struct StepperMotor {
    pub coil_bits: u8,
    pub step_index: i32,
    pub angle_deg: f32,
    pub last_phase_idx: Option<i32>,
    pub step_count: i64,
}

impl Default for StepperMotor {
    fn default() -> Self {
        Self {
            coil_bits: 0,
            step_index: 0,
            angle_deg: 0.0,
            last_phase_idx: None,
            step_count: 0,
        }
    }
}

impl StepperMotor {
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    pub fn drive_nibble(&mut self, nibble: u8) {
        let bits = nibble & 0x0F;
        self.coil_bits = bits;
        // 8-step half/full phase sequence table (handles single, dual, and active-low coil patterns)
        let phase = match bits {
            0b0001 | 0b1110 => Some(0),
            0b0011 => Some(1),
            0b0010 | 0b1101 => Some(2),
            0b0110 => Some(3),
            0b0100 | 0b1011 => Some(4),
            0b1100 => Some(5),
            0b1000 | 0b0111 => Some(6),
            0b1001 => Some(7),
            _ => None,
        };
        if let Some(p) = phase {
            if let Some(prev) = self.last_phase_idx {
                let mut diff = p - prev;
                if diff > 4 {
                    diff -= 8;
                } else if diff < -4 {
                    diff += 8;
                }
                if diff != 0 {
                    self.step_index += diff;
                    self.step_count += diff.abs() as i64;
                    // 7.5 degrees per full step (2 half-steps) => 3.75 deg per half-step
                    self.angle_deg = (self.angle_deg + (diff as f32) * 3.75).rem_euclid(360.0);
                }
            }
            self.last_phase_idx = Some(p);
        }
    }
}

/// ADC0804 8-bit Analog-to-Digital Converter (0.0V .. 5.0V -> 0x00 .. 0xFF).
#[derive(Debug, Clone)]
pub struct Adc0804 {
    pub analog_volts: f32,
    pub latched_value: u8,
    pub busy: bool,
}

impl Default for Adc0804 {
    fn default() -> Self {
        Self {
            analog_volts: 2.50,
            latched_value: 128,
            busy: false,
        }
    }
}

impl Adc0804 {
    pub fn reset(&mut self) {
        self.latched_value = self.sample();
        self.busy = false;
    }

    pub fn sample(&self) -> u8 {
        ((self.analog_volts.clamp(0.0, 5.0) / 5.0) * 255.0).round() as u8
    }

    pub fn start_conversion(&mut self) {
        self.latched_value = self.sample();
        self.busy = false;
    }

    pub fn read(&self) -> u8 {
        self.sample()
    }
}
