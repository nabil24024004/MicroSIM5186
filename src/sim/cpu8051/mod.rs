pub mod assembler;
pub mod kit;

use crate::sim::Diagnostic;

pub const CLOCK_HZ_8051: f64 = 11_059_200.0;
pub const MACHINE_CYCLE_HZ_8051: f64 = CLOCK_HZ_8051 / 12.0; // 921,600 Hz

// SFR direct addresses (offset = addr - 0x80)
pub const SFR_P0: u8 = 0x80;
pub const SFR_SP: u8 = 0x81;
pub const SFR_DPL: u8 = 0x82;
pub const SFR_DPH: u8 = 0x83;
pub const SFR_PCON: u8 = 0x87;
pub const SFR_TCON: u8 = 0x88;
pub const SFR_TMOD: u8 = 0x89;
pub const SFR_TL0: u8 = 0x8A;
pub const SFR_TL1: u8 = 0x8B;
pub const SFR_TH0: u8 = 0x8C;
pub const SFR_TH1: u8 = 0x8D;
pub const SFR_P1: u8 = 0x90;
pub const SFR_SCON: u8 = 0x98;
pub const SFR_SBUF: u8 = 0x99;
pub const SFR_P2: u8 = 0xA0;
pub const SFR_IE: u8 = 0xA8;
pub const SFR_P3: u8 = 0xB0;
pub const SFR_IP: u8 = 0xB8;
pub const SFR_PSW: u8 = 0xD0;
pub const SFR_ACC: u8 = 0xE0;
pub const SFR_B: u8 = 0xF0;

// Monitor ROM entry addresses in MDA-WinEMS51
pub const MON_RETURN: u16 = 0x8028;
pub const MON_LCD_CLR: u16 = 0x9073;
pub const MON_LCD_LNXX: u16 = 0x908D;
pub const MON_LCD_CH_OUT: u16 = 0x90EA;
pub const MON_LCD_STRING: u16 = 0x90FB;

pub trait Bus8051 {
    fn read_p0_pins(&self) -> u8;
    fn read_p1_pins(&self) -> u8;
    fn read_p2_pins(&self) -> u8;
    fn read_p3_pins(&self) -> u8;
    fn on_port_write(&mut self, port: u8, latch_val: u8);
    fn read_xdata(&mut self, addr: u16, xram: &[u8]) -> u8;
    fn write_xdata(&mut self, addr: u16, val: u8, xram: &mut [u8], cycle: u64);
    fn on_monitor_return(&mut self, cpu: &Cpu8051);
    fn on_lcd_clear(&mut self);
    fn on_lcd_command(&mut self, cmd: u8);
    fn on_lcd_char(&mut self, ch: u8);
}

#[derive(Debug, Clone)]
pub struct Cpu8051 {
    pub iram: [u8; 256],
    pub sfr: [u8; 128],
    pub xram: Vec<u8>,
    pub pc: u16,
    pub cycles: u64,
    pub isr_depth: u8,
}

impl Default for Cpu8051 {
    fn default() -> Self {
        let mut cpu = Self {
            iram: [0; 256],
            sfr: [0; 128],
            xram: vec![0xFF; 65536],
            pc: 0x0000,
            cycles: 0,
            isr_depth: 0,
        };
        cpu.reset(0x07);
        cpu
    }
}

impl Cpu8051 {
    pub fn reset(&mut self, initial_sp: u8) {
        self.iram = [0; 256];
        self.warm_reset(initial_sp);
    }

    /// Hardware RESET resets SFRs, PC, and interrupt state while preserving Internal RAM contents.
    pub fn warm_reset(&mut self, initial_sp: u8) {
        self.sfr = [0; 128];
        self.pc = 0x0000;
        self.cycles = 0;
        self.isr_depth = 0;
        self.write_sfr(SFR_P0, 0xFF);
        self.write_sfr(SFR_P1, 0xFF);
        self.write_sfr(SFR_P2, 0xFF);
        self.write_sfr(SFR_P3, 0xFF);
        self.write_sfr(SFR_SP, initial_sp);
        self.write_sfr(SFR_PSW, 0x00);
    }

    pub fn clear_xram(&mut self) {
        self.xram.fill(0xFF);
    }

    #[inline]
    pub fn read_sfr(&self, addr: u8) -> u8 {
        if addr >= 0x80 {
            self.sfr[(addr - 0x80) as usize]
        } else {
            0
        }
    }

    #[inline]
    pub fn write_sfr(&mut self, addr: u8, val: u8) {
        if addr >= 0x80 {
            self.sfr[(addr - 0x80) as usize] = val;
            if addr == SFR_ACC {
                self.update_parity();
            }
        }
    }

    #[inline]
    pub fn acc(&self) -> u8 {
        self.read_sfr(SFR_ACC)
    }

    #[inline]
    pub fn set_acc(&mut self, val: u8) {
        self.write_sfr(SFR_ACC, val);
    }

    #[inline]
    pub fn b_reg(&self) -> u8 {
        self.read_sfr(SFR_B)
    }

    #[inline]
    pub fn psw(&self) -> u8 {
        self.read_sfr(SFR_PSW)
    }

    #[inline]
    pub fn sp(&self) -> u8 {
        self.read_sfr(SFR_SP)
    }

    #[inline]
    pub fn dptr(&self) -> u16 {
        ((self.read_sfr(SFR_DPH) as u16) << 8) | (self.read_sfr(SFR_DPL) as u16)
    }

    #[inline]
    pub fn set_dptr(&mut self, v: u16) {
        self.write_sfr(SFR_DPH, (v >> 8) as u8);
        self.write_sfr(SFR_DPL, (v & 0xFF) as u8);
    }

    #[inline]
    pub fn carry(&self) -> bool {
        (self.psw() & 0x80) != 0
    }

    #[inline]
    pub fn set_carry(&mut self, c: bool) {
        let mut psw = self.psw();
        if c {
            psw |= 0x80;
        } else {
            psw &= !0x80;
        }
        self.write_sfr(SFR_PSW, psw);
    }

    #[inline]
    pub fn set_ac(&mut self, c: bool) {
        let mut psw = self.psw();
        if c {
            psw |= 0x40;
        } else {
            psw &= !0x40;
        }
        self.write_sfr(SFR_PSW, psw);
    }

    #[inline]
    pub fn set_ov(&mut self, ov: bool) {
        let mut psw = self.psw();
        if ov {
            psw |= 0x04;
        } else {
            psw &= !0x04;
        }
        self.write_sfr(SFR_PSW, psw);
    }

    #[inline]
    fn update_parity(&mut self) {
        let odd = (self.sfr[(SFR_ACC - 0x80) as usize].count_ones() & 1) == 1;
        let idx = (SFR_PSW - 0x80) as usize;
        if odd {
            self.sfr[idx] |= 0x01;
        } else {
            self.sfr[idx] &= !0x01;
        }
    }

    #[inline]
    pub fn reg_bank_base(&self) -> usize {
        (((self.psw() >> 3) & 0x03) as usize) * 8
    }

    #[inline]
    pub fn read_rn(&self, n: u8) -> u8 {
        self.iram[self.reg_bank_base() + ((n & 7) as usize)]
    }

    #[inline]
    pub fn write_rn(&mut self, n: u8, val: u8) {
        let idx = self.reg_bank_base() + ((n & 7) as usize);
        self.iram[idx] = val;
    }

    #[inline]
    fn push_byte(&mut self, val: u8) {
        let sp = self.sp().wrapping_add(1);
        self.write_sfr(SFR_SP, sp);
        self.iram[sp as usize] = val;
    }

    #[inline]
    fn pop_byte(&mut self) -> u8 {
        let sp = self.sp();
        let val = self.iram[sp as usize];
        self.write_sfr(SFR_SP, sp.wrapping_sub(1));
        val
    }

    #[inline]
    fn push_pc(&mut self) {
        let pc = self.pc;
        self.push_byte((pc & 0xFF) as u8);
        self.push_byte((pc >> 8) as u8);
    }

    #[inline]
    fn pop_pc(&mut self) -> u16 {
        let hi = self.pop_byte() as u16;
        let lo = self.pop_byte() as u16;
        (hi << 8) | lo
    }

    fn read_direct_pin(&self, addr: u8, bus: &dyn Bus8051) -> u8 {
        if addr < 0x80 {
            self.iram[addr as usize]
        } else {
            match addr {
                SFR_P0 => self.read_sfr(SFR_P0) & bus.read_p0_pins(),
                SFR_P1 => self.read_sfr(SFR_P1) & bus.read_p1_pins(),
                SFR_P2 => self.read_sfr(SFR_P2) & bus.read_p2_pins(),
                SFR_P3 => self.read_sfr(SFR_P3) & bus.read_p3_pins(),
                _ => self.read_sfr(addr),
            }
        }
    }

    fn read_direct_latch(&self, addr: u8) -> u8 {
        if addr < 0x80 {
            self.iram[addr as usize]
        } else {
            self.read_sfr(addr)
        }
    }

    fn write_direct(&mut self, addr: u8, val: u8, bus: &mut dyn Bus8051) {
        if addr < 0x80 {
            self.iram[addr as usize] = val;
        } else {
            self.write_sfr(addr, val);
            match addr {
                SFR_P0 => bus.on_port_write(0, val),
                SFR_P1 => bus.on_port_write(1, val),
                SFR_P2 => bus.on_port_write(2, val),
                SFR_P3 => bus.on_port_write(3, val),
                _ => {}
            }
        }
    }

    fn read_bit(&self, bit_addr: u8, bus: &dyn Bus8051, latch_mode: bool) -> bool {
        if bit_addr < 0x80 {
            let byte_addr = 0x20 + (bit_addr >> 3);
            let mask = 1 << (bit_addr & 7);
            (self.iram[byte_addr as usize] & mask) != 0
        } else {
            let sfr_addr = bit_addr & 0xF8;
            let mask = 1 << (bit_addr & 7);
            let val = if latch_mode {
                self.read_direct_latch(sfr_addr)
            } else {
                self.read_direct_pin(sfr_addr, bus)
            };
            (val & mask) != 0
        }
    }

    fn write_bit(&mut self, bit_addr: u8, bit_val: bool, bus: &mut dyn Bus8051) {
        if bit_addr < 0x80 {
            let byte_addr = 0x20 + (bit_addr >> 3);
            let mask = 1 << (bit_addr & 7);
            if bit_val {
                self.iram[byte_addr as usize] |= mask;
            } else {
                self.iram[byte_addr as usize] &= !mask;
            }
        } else {
            let sfr_addr = bit_addr & 0xF8;
            let mask = 1 << (bit_addr & 7);
            let mut val = self.read_direct_latch(sfr_addr);
            if bit_val {
                val |= mask;
            } else {
                val &= !mask;
            }
            self.write_direct(sfr_addr, val, bus);
        }
    }

    #[inline]
    fn fetch8(&mut self) -> u8 {
        let b = self.xram[self.pc as usize];
        self.pc = self.pc.wrapping_add(1);
        b
    }

    #[inline]
    fn fetch16(&mut self) -> u16 {
        let hi = self.fetch8() as u16;
        let lo = self.fetch8() as u16;
        (hi << 8) | lo
    }

    #[inline]
    fn rel_jump(&mut self, rel: u8) {
        self.pc = self.pc.wrapping_add((rel as i8) as i16 as u16);
    }

    fn add_acc(&mut self, operand: u8, with_carry: bool) {
        let a = self.acc();
        let c = if with_carry && self.carry() { 1u16 } else { 0u16 };
        let sum = (a as u16) + (operand as u16) + c;
        let res = (sum & 0xFF) as u8;
        let ac = ((a & 0x0F) as u16 + (operand & 0x0F) as u16 + c) > 0x0F;
        let ov = (((!(a ^ operand)) & (a ^ res)) & 0x80) != 0;
        self.set_acc(res);
        self.set_carry(sum > 0xFF);
        self.set_ac(ac);
        self.set_ov(ov);
    }

    fn subb_acc(&mut self, operand: u8) {
        let a = self.acc();
        let c = if self.carry() { 1u16 } else { 0u16 };
        let sub = (operand as u16) + c;
        let res = (a as i16 - sub as i16) as u8;
        let borrow = (a as u16) < sub;
        let ac = ((a & 0x0F) as u16) < ((operand & 0x0F) as u16 + c);
        let ov = (((a ^ operand) & (a ^ res)) & 0x80) != 0;
        self.set_acc(res);
        self.set_carry(borrow);
        self.set_ac(ac);
        self.set_ov(ov);
    }

    pub fn pulse_int0(&mut self) {
        let mut tcon = self.read_sfr(SFR_TCON);
        tcon |= 0x02; // IE0
        self.write_sfr(SFR_TCON, tcon);
    }

    pub fn tick_timers(&mut self, machine_cycles: u32, t0_pulses: u32, t1_pulses: u32) {
        let tmod = self.read_sfr(SFR_TMOD);
        let mut tcon = self.read_sfr(SFR_TCON);

        // Timer 0 (TR0 = bit 4 = 0x10)
        if (tcon & 0x10) != 0 {
            let is_counter = (tmod & 0x04) != 0;
            let ticks = if is_counter { t0_pulses } else { machine_cycles };
            let mode = tmod & 0x03;
            match mode {
                0 => {
                    // 13-bit timer
                    let mut tl = self.read_sfr(SFR_TL0) & 0x1F;
                    let mut th = self.read_sfr(SFR_TH0);
                    let mut val = ((th as u32) << 5) | (tl as u32);
                    val += ticks;
                    if val >= 8192 {
                        tcon |= 0x20; // TF0
                        val %= 8192;
                    }
                    th = ((val >> 5) & 0xFF) as u8;
                    tl = (val & 0x1F) as u8;
                    self.write_sfr(SFR_TL0, tl);
                    self.write_sfr(SFR_TH0, th);
                }
                1 => {
                    // 16-bit timer
                    let tl = self.read_sfr(SFR_TL0) as u32;
                    let th = self.read_sfr(SFR_TH0) as u32;
                    let mut val = (th << 8) | tl;
                    val += ticks;
                    if val >= 65536 {
                        tcon |= 0x20; // TF0
                        val &= 0xFFFF;
                    }
                    self.write_sfr(SFR_TH0, ((val >> 8) & 0xFF) as u8);
                    self.write_sfr(SFR_TL0, (val & 0xFF) as u8);
                }
                2 => {
                    // 8-bit auto-reload
                    let mut tl = self.read_sfr(SFR_TL0) as u32;
                    let th = self.read_sfr(SFR_TH0) as u32;
                    let reload = 256u32.saturating_sub(th).max(1);
                    let mut rem = ticks;
                    while rem > 0 {
                        let space = 256 - tl;
                        if rem >= space {
                            rem -= space;
                            tl = th;
                            tcon |= 0x20; // TF0
                            if rem >= reload && is_counter {
                                // Fast-forward bulk overflows if many pulses arrive simultaneously
                                // while preserving the single pending TF0 flag
                                rem %= reload;
                            }
                        } else {
                            tl += rem;
                            rem = 0;
                        }
                    }
                    self.write_sfr(SFR_TL0, (tl & 0xFF) as u8);
                }
                _ => {
                    // Mode 3: TL0 8-bit timer
                    let mut tl = self.read_sfr(SFR_TL0) as u32 + ticks;
                    if tl >= 256 {
                        tcon |= 0x20;
                        tl &= 0xFF;
                    }
                    self.write_sfr(SFR_TL0, tl as u8);
                }
            }
        }

        // Timer 1 (TR1 = bit 6 = 0x40)
        if (tcon & 0x40) != 0 {
            let is_counter = (tmod & 0x40) != 0;
            let ticks = if is_counter { t1_pulses } else { machine_cycles };
            let mode = (tmod >> 4) & 0x03;
            match mode {
                0 => {
                    let tl = self.read_sfr(SFR_TL1) & 0x1F;
                    let th = self.read_sfr(SFR_TH1);
                    let mut val = ((th as u32) << 5) | (tl as u32) + ticks;
                    if val >= 8192 {
                        tcon |= 0x80; // TF1
                        val %= 8192;
                    }
                    self.write_sfr(SFR_TH1, ((val >> 5) & 0xFF) as u8);
                    self.write_sfr(SFR_TL1, (val & 0x1F) as u8);
                }
                1 => {
                    let tl = self.read_sfr(SFR_TL1) as u32;
                    let th = self.read_sfr(SFR_TH1) as u32;
                    let mut val = (th << 8) | tl;
                    val += ticks;
                    if val >= 65536 {
                        tcon |= 0x80; // TF1
                        val &= 0xFFFF;
                    }
                    self.write_sfr(SFR_TH1, ((val >> 8) & 0xFF) as u8);
                    self.write_sfr(SFR_TL1, (val & 0xFF) as u8);
                }
                2 => {
                    let mut tl = self.read_sfr(SFR_TL1) as u32;
                    let th = self.read_sfr(SFR_TH1) as u32;
                    let space = 256 - tl;
                    if ticks >= space {
                        tcon |= 0x80;
                        let reload = 256u32.saturating_sub(th).max(1);
                        tl = th + ((ticks - space) % reload);
                    } else {
                        tl += ticks;
                    }
                    self.write_sfr(SFR_TL1, (tl & 0xFF) as u8);
                }
                _ => {}
            }
        }

        self.write_sfr(SFR_TCON, tcon);
    }

    fn maybe_dispatch_interrupt(&mut self) -> bool {
        let ie = self.read_sfr(SFR_IE);
        if (ie & 0x80) == 0 || self.isr_depth > 0 {
            return false;
        }
        let mut tcon = self.read_sfr(SFR_TCON);
        // Priority polling: IE0 (0x0003), TF0 (0x000B), IE1 (0x0013), TF1 (0x001B)
        if (ie & 0x01) != 0 && (tcon & 0x02) != 0 {
            tcon &= !0x02;
            self.write_sfr(SFR_TCON, tcon);
            self.push_pc();
            self.pc = 0x0003;
            self.isr_depth = 1;
            return true;
        }
        if (ie & 0x02) != 0 && (tcon & 0x20) != 0 {
            tcon &= !0x20;
            self.write_sfr(SFR_TCON, tcon);
            self.push_pc();
            self.pc = 0x000B;
            self.isr_depth = 1;
            return true;
        }
        if (ie & 0x04) != 0 && (tcon & 0x08) != 0 {
            tcon &= !0x08;
            self.write_sfr(SFR_TCON, tcon);
            self.push_pc();
            self.pc = 0x0013;
            self.isr_depth = 1;
            return true;
        }
        if (ie & 0x08) != 0 && (tcon & 0x80) != 0 {
            tcon &= !0x80;
            self.write_sfr(SFR_TCON, tcon);
            self.push_pc();
            self.pc = 0x001B;
            self.isr_depth = 1;
            return true;
        }
        false
    }

    /// Execute one 8051 instruction (or Monitor ROM trap). Returns machine cycles consumed.
    pub fn step(&mut self, bus: &mut dyn Bus8051) -> Result<u32, String> {
        if self.maybe_dispatch_interrupt() {
            self.cycles += 2;
            return Ok(2);
        }

        // Check MDA-WinEMS51 Monitor ROM entry traps
        if self.pc >= 0x8000 {
            match self.pc {
                0x8000 | MON_RETURN => {
                    bus.on_monitor_return(self);
                    return Ok(1);
                }
                MON_LCD_CLR => {
                    bus.on_lcd_clear();
                    self.pc = self.pop_pc();
                    self.cycles += 12;
                    return Ok(12);
                }
                MON_LCD_LNXX => {
                    let cmd = self.acc();
                    bus.on_lcd_command(cmd);
                    self.pc = self.pop_pc();
                    self.cycles += 12;
                    return Ok(12);
                }
                MON_LCD_CH_OUT => {
                    let ch = self.acc();
                    bus.on_lcd_char(ch);
                    self.pc = self.pop_pc();
                    self.cycles += 12;
                    return Ok(12);
                }
                MON_LCD_STRING => {
                    let mut ptr = self.pop_pc();
                    for _ in 0..128 {
                        let b = self.xram[ptr as usize];
                        ptr = ptr.wrapping_add(1);
                        if b == 0 {
                            break;
                        }
                        bus.on_lcd_char(b);
                    }
                    self.pc = ptr;
                    self.cycles += 24;
                    return Ok(24);
                }
                other => {
                    return Err(format!(
                        "Executed unmapped Monitor ROM address {:04X}H",
                        other
                    ));
                }
            }
        }

        let op = self.fetch8();
        let mut cyc = 1u32;

        match op {
            0x00 => {} // NOP
            0x01 | 0x21 | 0x41 | 0x61 | 0x81 | 0xA1 | 0xC1 | 0xE1 => {
                // AJMP
                let lo = self.fetch8() as u16;
                let page = (op >> 5) as u16;
                self.pc = (self.pc & 0xF800) | (page << 8) | lo;
                cyc = 2;
            }
            0x11 | 0x31 | 0x51 | 0x71 | 0x91 | 0xB1 | 0xD1 | 0xF1 => {
                // ACALL
                let lo = self.fetch8() as u16;
                let page = (op >> 5) as u16;
                self.push_pc();
                self.pc = (self.pc & 0xF800) | (page << 8) | lo;
                cyc = 2;
            }
            0x02 => {
                // LJMP
                self.pc = self.fetch16();
                cyc = 2;
            }
            0x12 => {
                // LCALL
                let target = self.fetch16();
                self.push_pc();
                self.pc = target;
                cyc = 2;
            }
            0x22 => {
                // RET
                self.pc = self.pop_pc();
                cyc = 2;
            }
            0x32 => {
                // RETI
                self.pc = self.pop_pc();
                self.isr_depth = self.isr_depth.saturating_sub(1);
                cyc = 2;
            }
            0x03 => {
                let a = self.acc();
                self.set_acc(a.rotate_right(1));
            }
            0x13 => {
                let a = self.acc();
                let c = if self.carry() { 0x80 } else { 0 };
                self.set_carry((a & 0x01) != 0);
                self.set_acc((a >> 1) | c);
            }
            0x23 => {
                let a = self.acc();
                self.set_acc(a.rotate_left(1));
            }
            0x33 => {
                let a = self.acc();
                let c = if self.carry() { 1 } else { 0 };
                self.set_carry((a & 0x80) != 0);
                self.set_acc((a << 1) | c);
            }
            0x04 => self.set_acc(self.acc().wrapping_add(1)),
            0x14 => self.set_acc(self.acc().wrapping_sub(1)),
            0x05 => {
                let d = self.fetch8();
                let v = self.read_direct_latch(d).wrapping_add(1);
                self.write_direct(d, v, bus);
            }
            0x15 => {
                let d = self.fetch8();
                let v = self.read_direct_latch(d).wrapping_sub(1);
                self.write_direct(d, v, bus);
            }
            0x06..=0x07 => {
                let idx = self.read_rn(op & 1) as usize;
                self.iram[idx] = self.iram[idx].wrapping_add(1);
            }
            0x16..=0x17 => {
                let idx = self.read_rn(op & 1) as usize;
                self.iram[idx] = self.iram[idx].wrapping_sub(1);
            }
            0x08..=0x0F => {
                let r = op & 7;
                let v = self.read_rn(r).wrapping_add(1);
                self.write_rn(r, v);
            }
            0x18..=0x1F => {
                let r = op & 7;
                let v = self.read_rn(r).wrapping_sub(1);
                self.write_rn(r, v);
            }
            0x10 => {
                // JBC bit, rel
                let bit = self.fetch8();
                let rel = self.fetch8();
                if self.read_bit(bit, bus, true) {
                    self.write_bit(bit, false, bus);
                    self.rel_jump(rel);
                }
                cyc = 2;
            }
            0x20 => {
                // JB bit, rel
                let bit = self.fetch8();
                let rel = self.fetch8();
                if self.read_bit(bit, bus, false) {
                    self.rel_jump(rel);
                }
                cyc = 2;
            }
            0x30 => {
                // JNB bit, rel
                let bit = self.fetch8();
                let rel = self.fetch8();
                if !self.read_bit(bit, bus, false) {
                    self.rel_jump(rel);
                }
                cyc = 2;
            }
            0x40 => {
                let rel = self.fetch8();
                if self.carry() {
                    self.rel_jump(rel);
                }
                cyc = 2;
            }
            0x50 => {
                let rel = self.fetch8();
                if !self.carry() {
                    self.rel_jump(rel);
                }
                cyc = 2;
            }
            0x60 => {
                let rel = self.fetch8();
                if self.acc() == 0 {
                    self.rel_jump(rel);
                }
                cyc = 2;
            }
            0x70 => {
                let rel = self.fetch8();
                if self.acc() != 0 {
                    self.rel_jump(rel);
                }
                cyc = 2;
            }
            0x80 => {
                let rel = self.fetch8();
                self.rel_jump(rel);
                cyc = 2;
            }
            0x24 => {
                let v = self.fetch8();
                self.add_acc(v, false);
            }
            0x25 => {
                let d = self.fetch8();
                let v = self.read_direct_pin(d, bus);
                self.add_acc(v, false);
            }
            0x26..=0x27 => {
                let v = self.iram[self.read_rn(op & 1) as usize];
                self.add_acc(v, false);
            }
            0x28..=0x2F => {
                let v = self.read_rn(op & 7);
                self.add_acc(v, false);
            }
            0x34 => {
                let v = self.fetch8();
                self.add_acc(v, true);
            }
            0x35 => {
                let d = self.fetch8();
                let v = self.read_direct_pin(d, bus);
                self.add_acc(v, true);
            }
            0x36..=0x37 => {
                let v = self.iram[self.read_rn(op & 1) as usize];
                self.add_acc(v, true);
            }
            0x38..=0x3F => {
                let v = self.read_rn(op & 7);
                self.add_acc(v, true);
            }
            0x42 => {
                let d = self.fetch8();
                let v = self.read_direct_latch(d) | self.acc();
                self.write_direct(d, v, bus);
            }
            0x43 => {
                let d = self.fetch8();
                let imm = self.fetch8();
                let v = self.read_direct_latch(d) | imm;
                self.write_direct(d, v, bus);
                cyc = 2;
            }
            0x44 => {
                let imm = self.fetch8();
                self.set_acc(self.acc() | imm);
            }
            0x45 => {
                let d = self.fetch8();
                let v = self.read_direct_pin(d, bus);
                self.set_acc(self.acc() | v);
            }
            0x46..=0x47 => {
                let v = self.iram[self.read_rn(op & 1) as usize];
                self.set_acc(self.acc() | v);
            }
            0x48..=0x4F => {
                let v = self.read_rn(op & 7);
                self.set_acc(self.acc() | v);
            }
            0x52 => {
                let d = self.fetch8();
                let v = self.read_direct_latch(d) & self.acc();
                self.write_direct(d, v, bus);
            }
            0x53 => {
                let d = self.fetch8();
                let imm = self.fetch8();
                let v = self.read_direct_latch(d) & imm;
                self.write_direct(d, v, bus);
                cyc = 2;
            }
            0x54 => {
                let imm = self.fetch8();
                self.set_acc(self.acc() & imm);
            }
            0x55 => {
                let d = self.fetch8();
                let v = self.read_direct_pin(d, bus);
                self.set_acc(self.acc() & v);
            }
            0x56..=0x57 => {
                let v = self.iram[self.read_rn(op & 1) as usize];
                self.set_acc(self.acc() & v);
            }
            0x58..=0x5F => {
                let v = self.read_rn(op & 7);
                self.set_acc(self.acc() & v);
            }
            0x62 => {
                let d = self.fetch8();
                let v = self.read_direct_latch(d) ^ self.acc();
                self.write_direct(d, v, bus);
            }
            0x63 => {
                let d = self.fetch8();
                let imm = self.fetch8();
                let v = self.read_direct_latch(d) ^ imm;
                self.write_direct(d, v, bus);
                cyc = 2;
            }
            0x64 => {
                let imm = self.fetch8();
                self.set_acc(self.acc() ^ imm);
            }
            0x65 => {
                let d = self.fetch8();
                let v = self.read_direct_pin(d, bus);
                self.set_acc(self.acc() ^ v);
            }
            0x66..=0x67 => {
                let v = self.iram[self.read_rn(op & 1) as usize];
                self.set_acc(self.acc() ^ v);
            }
            0x68..=0x6F => {
                let v = self.read_rn(op & 7);
                self.set_acc(self.acc() ^ v);
            }
            0x72 => {
                let bit = self.fetch8();
                let b = self.read_bit(bit, bus, false);
                let c = self.carry();
                self.set_carry(c | b);
                cyc = 2;
            }
            0xA0 => {
                let bit = self.fetch8();
                let b = !self.read_bit(bit, bus, false);
                let c = self.carry();
                self.set_carry(c | b);
                cyc = 2;
            }
            0x82 => {
                let bit = self.fetch8();
                let b = self.read_bit(bit, bus, false);
                let c = self.carry();
                self.set_carry(c & b);
                cyc = 2;
            }
            0xB0 => {
                let bit = self.fetch8();
                let b = !self.read_bit(bit, bus, false);
                let c = self.carry();
                self.set_carry(c & b);
                cyc = 2;
            }
            0x73 => {
                // JMP @A+DPTR
                self.pc = self.dptr().wrapping_add(self.acc() as u16);
                cyc = 2;
            }
            0x83 => {
                // MOVC A, @A+PC
                let addr = self.pc.wrapping_add(self.acc() as u16);
                self.set_acc(self.xram[addr as usize]);
                cyc = 2;
            }
            0x93 => {
                // MOVC A, @A+DPTR
                let addr = self.dptr().wrapping_add(self.acc() as u16);
                self.set_acc(self.xram[addr as usize]);
                cyc = 2;
            }
            0x74 => {
                let v = self.fetch8();
                self.set_acc(v);
            }
            0x75 => {
                let d = self.fetch8();
                let v = self.fetch8();
                self.write_direct(d, v, bus);
                cyc = 2;
            }
            0x76..=0x77 => {
                let idx = self.read_rn(op & 1) as usize;
                self.iram[idx] = self.fetch8();
            }
            0x78..=0x7F => {
                let v = self.fetch8();
                self.write_rn(op & 7, v);
            }
            0x84 => {
                // DIV AB
                let a = self.acc();
                let b = self.b_reg();
                self.set_carry(false);
                if b == 0 {
                    self.set_ov(true);
                } else {
                    self.set_acc(a / b);
                    self.write_sfr(SFR_B, a % b);
                    self.set_ov(false);
                }
                cyc = 4;
            }
            0xA4 => {
                // MUL AB
                let prod = (self.acc() as u16) * (self.b_reg() as u16);
                self.set_acc((prod & 0xFF) as u8);
                self.write_sfr(SFR_B, (prod >> 8) as u8);
                self.set_carry(false);
                self.set_ov(prod > 0xFF);
                cyc = 4;
            }
            0x85 => {
                // MOV dst_dir, src_dir (opcode stream: src, dst)
                let src = self.fetch8();
                let dst = self.fetch8();
                let v = self.read_direct_pin(src, bus);
                self.write_direct(dst, v, bus);
                cyc = 2;
            }
            0x86..=0x87 => {
                let dst = self.fetch8();
                let v = self.iram[self.read_rn(op & 1) as usize];
                self.write_direct(dst, v, bus);
                cyc = 2;
            }
            0x88..=0x8F => {
                let dst = self.fetch8();
                let v = self.read_rn(op & 7);
                self.write_direct(dst, v, bus);
                cyc = 2;
            }
            0x90 => {
                let v = self.fetch16();
                self.set_dptr(v);
                cyc = 2;
            }
            0x92 => {
                let bit = self.fetch8();
                let c = self.carry();
                self.write_bit(bit, c, bus);
                cyc = 2;
            }
            0xA2 => {
                let bit = self.fetch8();
                let b = self.read_bit(bit, bus, false);
                self.set_carry(b);
                cyc = 2;
            }
            0x94 => {
                let v = self.fetch8();
                self.subb_acc(v);
            }
            0x95 => {
                let d = self.fetch8();
                let v = self.read_direct_pin(d, bus);
                self.subb_acc(v);
            }
            0x96..=0x97 => {
                let v = self.iram[self.read_rn(op & 1) as usize];
                self.subb_acc(v);
            }
            0x98..=0x9F => {
                let v = self.read_rn(op & 7);
                self.subb_acc(v);
            }
            0xA3 => {
                let d = self.dptr().wrapping_add(1);
                self.set_dptr(d);
                cyc = 2;
            }
            0xA6..=0xA7 => {
                let src = self.fetch8();
                let v = self.read_direct_pin(src, bus);
                let idx = self.read_rn(op & 1) as usize;
                self.iram[idx] = v;
                cyc = 2;
            }
            0xA8..=0xAF => {
                let src = self.fetch8();
                let v = self.read_direct_pin(src, bus);
                self.write_rn(op & 7, v);
                cyc = 2;
            }
            0xB2 => {
                let bit = self.fetch8();
                let b = self.read_bit(bit, bus, true);
                self.write_bit(bit, !b, bus);
            }
            0xB3 => {
                let c = self.carry();
                self.set_carry(!c);
            }
            0xC2 => {
                let bit = self.fetch8();
                self.write_bit(bit, false, bus);
            }
            0xC3 => self.set_carry(false),
            0xD2 => {
                let bit = self.fetch8();
                self.write_bit(bit, true, bus);
            }
            0xD3 => self.set_carry(true),
            0xB4 => {
                let imm = self.fetch8();
                let rel = self.fetch8();
                let a = self.acc();
                self.set_carry(a < imm);
                if a != imm {
                    self.rel_jump(rel);
                }
                cyc = 2;
            }
            0xB5 => {
                let d = self.fetch8();
                let rel = self.fetch8();
                let a = self.acc();
                let rhs = self.read_direct_pin(d, bus);
                self.set_carry(a < rhs);
                if a != rhs {
                    self.rel_jump(rel);
                }
                cyc = 2;
            }
            0xB6..=0xB7 => {
                let imm = self.fetch8();
                let rel = self.fetch8();
                let lhs = self.iram[self.read_rn(op & 1) as usize];
                self.set_carry(lhs < imm);
                if lhs != imm {
                    self.rel_jump(rel);
                }
                cyc = 2;
            }
            0xB8..=0xBF => {
                let imm = self.fetch8();
                let rel = self.fetch8();
                let lhs = self.read_rn(op & 7);
                self.set_carry(lhs < imm);
                if lhs != imm {
                    self.rel_jump(rel);
                }
                cyc = 2;
            }
            0xC0 => {
                let d = self.fetch8();
                let v = self.read_direct_latch(d);
                self.push_byte(v);
                cyc = 2;
            }
            0xD0 => {
                let d = self.fetch8();
                let v = self.pop_byte();
                self.write_direct(d, v, bus);
                cyc = 2;
            }
            0xC4 => {
                let a = self.acc();
                self.set_acc((a << 4) | (a >> 4));
            }
            0xC5 => {
                let d = self.fetch8();
                let a = self.acc();
                let v = self.read_direct_latch(d);
                self.set_acc(v);
                self.write_direct(d, a, bus);
            }
            0xC6..=0xC7 => {
                let idx = self.read_rn(op & 1) as usize;
                let a = self.acc();
                let v = self.iram[idx];
                self.set_acc(v);
                self.iram[idx] = a;
            }
            0xC8..=0xCF => {
                let r = op & 7;
                let a = self.acc();
                let v = self.read_rn(r);
                self.set_acc(v);
                self.write_rn(r, a);
            }
            0xD4 => {
                // DA A
                let mut a = self.acc() as u16;
                let psw = self.psw();
                let ac = (psw & 0x40) != 0;
                let cy = (psw & 0x80) != 0;
                if (a & 0x0F) > 9 || ac {
                    a += 6;
                }
                let new_cy = cy || (a > 0xFF);
                if ((a & 0xF0) >> 4) > 9 || new_cy {
                    a += 0x60;
                }
                self.set_carry(new_cy || (a > 0xFF));
                self.set_acc((a & 0xFF) as u8);
            }
            0xD5 => {
                let d = self.fetch8();
                let rel = self.fetch8();
                let v = self.read_direct_latch(d).wrapping_sub(1);
                self.write_direct(d, v, bus);
                if v != 0 {
                    self.rel_jump(rel);
                }
                cyc = 2;
            }
            0xD6..=0xD7 => {
                let idx = self.read_rn(op & 1) as usize;
                let a = self.acc();
                let v = self.iram[idx];
                self.set_acc((a & 0xF0) | (v & 0x0F));
                self.iram[idx] = (v & 0xF0) | (a & 0x0F);
            }
            0xD8..=0xDF => {
                let r = op & 7;
                let rel = self.fetch8();
                let v = self.read_rn(r).wrapping_sub(1);
                self.write_rn(r, v);
                if v != 0 {
                    self.rel_jump(rel);
                }
                cyc = 2;
            }
            0xE0 => {
                let dptr = self.dptr();
                let v = bus.read_xdata(dptr, &self.xram);
                self.set_acc(v);
                cyc = 2;
            }
            0xE2..=0xE3 => {
                let p2 = self.read_sfr(SFR_P2) as u16;
                let addr = (p2 << 8) | (self.read_rn(op & 1) as u16);
                let v = bus.read_xdata(addr, &self.xram);
                self.set_acc(v);
                cyc = 2;
            }
            0xF0 => {
                let dptr = self.dptr();
                let a = self.acc();
                bus.write_xdata(dptr, a, &mut self.xram, self.cycles);
                cyc = 2;
            }
            0xF2..=0xF3 => {
                let p2 = self.read_sfr(SFR_P2) as u16;
                let addr = (p2 << 8) | (self.read_rn(op & 1) as u16);
                let a = self.acc();
                bus.write_xdata(addr, a, &mut self.xram, self.cycles);
                cyc = 2;
            }
            0xE4 => self.set_acc(0),
            0xF4 => self.set_acc(!self.acc()),
            0xE5 => {
                let d = self.fetch8();
                let v = self.read_direct_pin(d, bus);
                self.set_acc(v);
            }
            0xE6..=0xE7 => {
                let v = self.iram[self.read_rn(op & 1) as usize];
                self.set_acc(v);
            }
            0xE8..=0xEF => {
                let v = self.read_rn(op & 7);
                self.set_acc(v);
            }
            0xF5 => {
                let d = self.fetch8();
                let a = self.acc();
                self.write_direct(d, a, bus);
            }
            0xF6..=0xF7 => {
                let idx = self.read_rn(op & 1) as usize;
                self.iram[idx] = self.acc();
            }
            0xF8..=0xFF => {
                let a = self.acc();
                self.write_rn(op & 7, a);
            }
            0xA5 => {
                return Err("Executed invalid 8051 opcode A5H".into());
            }
        }

        self.cycles += cyc as u64;
        Ok(cyc)
    }
}

pub fn format_assembly_diagnostics(errs: &[Diagnostic]) -> String {
    errs.iter()
        .map(|d| format!("Line {}: {}", d.line, d.message))
        .collect::<Vec<_>>()
        .join("\n")
}
