pub mod assembler;
pub mod kit;

pub const CLOCK_HZ_8086: f64 = 4_770_000.0;

pub trait IoBus8086 {
    fn port_in_8(&mut self, port: u16, cycle: u64) -> u8;
    fn port_out_8(&mut self, port: u16, val: u8, cycle: u64);
    fn on_halt_or_int(&mut self, cpu: &Cpu8086, int_num: Option<u8>);
}

#[derive(Debug, Clone)]
pub struct Cpu8086 {
    pub ax: u16,
    pub bx: u16,
    pub cx: u16,
    pub dx: u16,
    pub si: u16,
    pub di: u16,
    pub bp: u16,
    pub sp: u16,
    pub cs: u16,
    pub ds: u16,
    pub es: u16,
    pub ss: u16,
    pub ip: u16,
    pub flags: u16,
    pub ram: Vec<u8>,
    pub halted: bool,
    pub cycles: u64,
}

impl Default for Cpu8086 {
    fn default() -> Self {
        let mut cpu = Self {
            ax: 0,
            bx: 0,
            cx: 0,
            dx: 0,
            si: 0,
            di: 0,
            bp: 0,
            sp: 0xFFFE,
            cs: 0x0000,
            ds: 0x0000,
            es: 0x0000,
            ss: 0x0000,
            ip: 0x1000,
            flags: 0x0202, // IF=1
            ram: vec![0; 1024 * 1024],
            halted: false,
            cycles: 0,
        };
        cpu.reset();
        cpu
    }
}

pub const FL_CF: u16 = 1 << 0;
pub const FL_PF: u16 = 1 << 2;
pub const FL_AF: u16 = 1 << 4;
pub const FL_ZF: u16 = 1 << 6;
pub const FL_SF: u16 = 1 << 7;
pub const FL_IF: u16 = 1 << 9;
pub const FL_DF: u16 = 1 << 10;
pub const FL_OF: u16 = 1 << 11;

impl Cpu8086 {
    pub fn reset(&mut self) {
        self.ax = 0;
        self.bx = 0;
        self.cx = 0;
        self.dx = 0;
        self.si = 0;
        self.di = 0;
        self.bp = 0;
        self.sp = 0xFFFE;
        self.cs = 0x0000;
        self.ds = 0x0000;
        self.es = 0x0000;
        self.ss = 0x0000;
        self.ip = 0x1000;
        self.flags = 0x0202;
        self.halted = false;
        self.cycles = 0;
    }

    pub fn clear_ram(&mut self) {
        self.ram.fill(0);
    }

    #[inline]
    pub fn phys_addr(seg: u16, off: u16) -> usize {
        (((seg as usize) << 4) + (off as usize)) & 0xF_FFFF
    }

    #[inline]
    pub fn read8(&self, seg: u16, off: u16) -> u8 {
        self.ram[Self::phys_addr(seg, off)]
    }

    #[inline]
    pub fn write8(&mut self, seg: u16, off: u16, val: u8) {
        let idx = Self::phys_addr(seg, off);
        self.ram[idx] = val;
    }

    #[inline]
    pub fn read16(&self, seg: u16, off: u16) -> u16 {
        let lo = self.read8(seg, off) as u16;
        let hi = self.read8(seg, off.wrapping_add(1)) as u16;
        (hi << 8) | lo
    }

    #[inline]
    pub fn write16(&mut self, seg: u16, off: u16, val: u16) {
        self.write8(seg, off, (val & 0xFF) as u8);
        self.write8(seg, off.wrapping_add(1), (val >> 8) as u8);
    }

    #[inline]
    pub fn al(&self) -> u8 {
        (self.ax & 0xFF) as u8
    }

    #[inline]
    pub fn ah(&self) -> u8 {
        (self.ax >> 8) as u8
    }

    #[inline]
    pub fn set_al(&mut self, v: u8) {
        self.ax = (self.ax & 0xFF00) | (v as u16);
    }

    #[inline]
    pub fn set_ah(&mut self, v: u8) {
        self.ax = (self.ax & 0x00FF) | ((v as u16) << 8);
    }

    pub fn reg8(&self, idx: u8) -> u8 {
        match idx & 7 {
            0 => (self.ax & 0xFF) as u8,
            1 => (self.cx & 0xFF) as u8,
            2 => (self.dx & 0xFF) as u8,
            3 => (self.bx & 0xFF) as u8,
            4 => (self.ax >> 8) as u8,
            5 => (self.cx >> 8) as u8,
            6 => (self.dx >> 8) as u8,
            _ => (self.bx >> 8) as u8,
        }
    }

    pub fn set_reg8(&mut self, idx: u8, v: u8) {
        match idx & 7 {
            0 => self.ax = (self.ax & 0xFF00) | (v as u16),
            1 => self.cx = (self.cx & 0xFF00) | (v as u16),
            2 => self.dx = (self.dx & 0xFF00) | (v as u16),
            3 => self.bx = (self.bx & 0xFF00) | (v as u16),
            4 => self.ax = (self.ax & 0x00FF) | ((v as u16) << 8),
            5 => self.cx = (self.cx & 0x00FF) | ((v as u16) << 8),
            6 => self.dx = (self.dx & 0x00FF) | ((v as u16) << 8),
            _ => self.bx = (self.bx & 0x00FF) | ((v as u16) << 8),
        }
    }

    pub fn reg16(&self, idx: u8) -> u16 {
        match idx & 7 {
            0 => self.ax,
            1 => self.cx,
            2 => self.dx,
            3 => self.bx,
            4 => self.sp,
            5 => self.bp,
            6 => self.si,
            _ => self.di,
        }
    }

    pub fn set_reg16(&mut self, idx: u8, v: u16) {
        match idx & 7 {
            0 => self.ax = v,
            1 => self.cx = v,
            2 => self.dx = v,
            3 => self.bx = v,
            4 => self.sp = v,
            5 => self.bp = v,
            6 => self.si = v,
            _ => self.di = v,
        }
    }

    pub fn seg(&self, idx: u8) -> u16 {
        match idx & 3 {
            0 => self.es,
            1 => self.cs,
            2 => self.ss,
            _ => self.ds,
        }
    }

    pub fn set_seg(&mut self, idx: u8, v: u16) {
        match idx & 3 {
            0 => self.es = v,
            1 => self.cs = v,
            2 => self.ss = v,
            _ => self.ds = v,
        }
    }

    #[inline]
    pub fn flag(&self, bit: u16) -> bool {
        (self.flags & bit) != 0
    }

    #[inline]
    pub fn set_flag(&mut self, bit: u16, on: bool) {
        if on {
            self.flags |= bit;
        } else {
            self.flags &= !bit;
        }
    }

    #[inline]
    fn fetch8(&mut self) -> u8 {
        let b = self.read8(self.cs, self.ip);
        self.ip = self.ip.wrapping_add(1);
        b
    }

    #[inline]
    fn fetch16(&mut self) -> u16 {
        let lo = self.fetch8() as u16;
        let hi = self.fetch8() as u16;
        (hi << 8) | lo
    }

    #[inline]
    fn push16(&mut self, v: u16) {
        self.sp = self.sp.wrapping_sub(2);
        self.write16(self.ss, self.sp, v);
    }

    #[inline]
    fn pop16(&mut self) -> u16 {
        let v = self.read16(self.ss, self.sp);
        self.sp = self.sp.wrapping_add(2);
        v
    }

    fn set_szp8(&mut self, v: u8) {
        self.set_flag(FL_ZF, v == 0);
        self.set_flag(FL_SF, (v & 0x80) != 0);
        self.set_flag(FL_PF, (v.count_ones() & 1) == 0);
    }

    fn set_szp16(&mut self, v: u16) {
        self.set_flag(FL_ZF, v == 0);
        self.set_flag(FL_SF, (v & 0x8000) != 0);
        self.set_flag(FL_PF, ((v as u8).count_ones() & 1) == 0);
    }

    fn alu8(&mut self, op_idx: u8, a: u8, b: u8) -> u8 {
        let cin = if self.flag(FL_CF) { 1u16 } else { 0u16 };
        match op_idx & 7 {
            0 | 2 => {
                // ADD / ADC
                let c = if op_idx == 2 { cin } else { 0 };
                let sum = (a as u16) + (b as u16) + c;
                let res = (sum & 0xFF) as u8;
                self.set_flag(FL_CF, sum > 0xFF);
                self.set_flag(FL_AF, ((a & 0xF) as u16 + (b & 0xF) as u16 + c) > 0xF);
                self.set_flag(FL_OF, ((!(a ^ b)) & (a ^ res) & 0x80) != 0);
                self.set_szp8(res);
                res
            }
            3 | 5 | 7 => {
                // SBB / SUB / CMP
                let c = if op_idx == 3 { cin } else { 0 };
                let sub = (b as u16) + c;
                let res = (a as i16 - sub as i16) as u8;
                self.set_flag(FL_CF, (a as u16) < sub);
                self.set_flag(FL_AF, ((a & 0xF) as u16) < ((b & 0xF) as u16 + c));
                self.set_flag(FL_OF, ((a ^ b) & (a ^ res) & 0x80) != 0);
                self.set_szp8(res);
                if op_idx == 7 { a } else { res }
            }
            1 => {
                // OR
                let res = a | b;
                self.set_flag(FL_CF, false);
                self.set_flag(FL_OF, false);
                self.set_szp8(res);
                res
            }
            4 => {
                // AND
                let res = a & b;
                self.set_flag(FL_CF, false);
                self.set_flag(FL_OF, false);
                self.set_szp8(res);
                res
            }
            _ => {
                // XOR
                let res = a ^ b;
                self.set_flag(FL_CF, false);
                self.set_flag(FL_OF, false);
                self.set_szp8(res);
                res
            }
        }
    }

    fn alu16(&mut self, op_idx: u8, a: u16, b: u16) -> u16 {
        let cin = if self.flag(FL_CF) { 1u32 } else { 0u32 };
        match op_idx & 7 {
            0 | 2 => {
                let c = if op_idx == 2 { cin } else { 0 };
                let sum = (a as u32) + (b as u32) + c;
                let res = (sum & 0xFFFF) as u16;
                self.set_flag(FL_CF, sum > 0xFFFF);
                self.set_flag(FL_AF, ((a & 0xF) as u32 + (b & 0xF) as u32 + c) > 0xF);
                self.set_flag(FL_OF, ((!(a ^ b)) & (a ^ res) & 0x8000) != 0);
                self.set_szp16(res);
                res
            }
            3 | 5 | 7 => {
                let c = if op_idx == 3 { cin } else { 0 };
                let sub = (b as u32) + c;
                let res = (a as i32 - sub as i32) as u16;
                self.set_flag(FL_CF, (a as u32) < sub);
                self.set_flag(FL_AF, ((a & 0xF) as u32) < ((b & 0xF) as u32 + c));
                self.set_flag(FL_OF, ((a ^ b) & (a ^ res) & 0x8000) != 0);
                self.set_szp16(res);
                if op_idx == 7 { a } else { res }
            }
            1 => {
                let res = a | b;
                self.set_flag(FL_CF, false);
                self.set_flag(FL_OF, false);
                self.set_szp16(res);
                res
            }
            4 => {
                let res = a & b;
                self.set_flag(FL_CF, false);
                self.set_flag(FL_OF, false);
                self.set_szp16(res);
                res
            }
            _ => {
                let res = a ^ b;
                self.set_flag(FL_CF, false);
                self.set_flag(FL_OF, false);
                self.set_szp16(res);
                res
            }
        }
    }

    fn decode_modrm(&mut self, modrm: u8, seg_override: Option<u16>) -> ModRmLoc {
        let md = (modrm >> 6) & 3;
        let reg = (modrm >> 3) & 7;
        let rm = modrm & 7;
        if md == 3 {
            return ModRmLoc::Reg { reg, rm };
        }
        let mut uses_bp = false;
        let base = if md == 0 && rm == 6 {
            self.fetch16()
        } else {
            let eff = match rm {
                0 => self.bx.wrapping_add(self.si),
                1 => self.bx.wrapping_add(self.di),
                2 => {
                    uses_bp = true;
                    self.bp.wrapping_add(self.si)
                }
                3 => {
                    uses_bp = true;
                    self.bp.wrapping_add(self.di)
                }
                4 => self.si,
                5 => self.di,
                6 => {
                    uses_bp = true;
                    self.bp
                }
                _ => self.bx,
            };
            let disp: u16 = match md {
                1 => (self.fetch8() as i8) as i16 as u16,
                2 => self.fetch16(),
                _ => 0,
            };
            eff.wrapping_add(disp)
        };
        let seg = seg_override.unwrap_or(if uses_bp { self.ss } else { self.ds });
        ModRmLoc::Mem { reg, seg, off: base }
    }

    fn read_rm8(&self, loc: ModRmLoc) -> u8 {
        match loc {
            ModRmLoc::Reg { rm, .. } => self.reg8(rm),
            ModRmLoc::Mem { seg, off, .. } => self.read8(seg, off),
        }
    }

    fn write_rm8(&mut self, loc: ModRmLoc, v: u8) {
        match loc {
            ModRmLoc::Reg { rm, .. } => self.set_reg8(rm, v),
            ModRmLoc::Mem { seg, off, .. } => self.write8(seg, off, v),
        }
    }

    fn read_rm16(&self, loc: ModRmLoc) -> u16 {
        match loc {
            ModRmLoc::Reg { rm, .. } => self.reg16(rm),
            ModRmLoc::Mem { seg, off, .. } => self.read16(seg, off),
        }
    }

    fn write_rm16(&mut self, loc: ModRmLoc, v: u16) {
        match loc {
            ModRmLoc::Reg { rm, .. } => self.set_reg16(rm, v),
            ModRmLoc::Mem { seg, off, .. } => self.write16(seg, off, v),
        }
    }

    fn eval_cond(&self, cc: u8) -> bool {
        let cf = self.flag(FL_CF);
        let zf = self.flag(FL_ZF);
        let sf = self.flag(FL_SF);
        let of = self.flag(FL_OF);
        let pf = self.flag(FL_PF);
        match cc & 0x0F {
            0x0 => of,
            0x1 => !of,
            0x2 => cf,
            0x3 => !cf,
            0x4 => zf,
            0x5 => !zf,
            0x6 => cf || zf,
            0x7 => !cf && !zf,
            0x8 => sf,
            0x9 => !sf,
            0xA => pf,
            0xB => !pf,
            0xC => sf != of,
            0xD => sf == of,
            0xE => zf || (sf != of),
            _ => !zf && (sf == of),
        }
    }

    /// Execute one 8086 instruction. Returns estimated clock cycles consumed.
    pub fn step(&mut self, bus: &mut dyn IoBus8086) -> Result<u32, String> {
        if self.halted {
            return Ok(1);
        }

        let mut seg_override: Option<u16> = None;
        let mut rep_prefix: u8 = 0; // 0=none, 1=REPNZ, 2=REPZ
        let mut op = self.fetch8();
        for _ in 0..4 {
            match op {
                0x26 => seg_override = Some(self.es),
                0x2E => seg_override = Some(self.cs),
                0x36 => seg_override = Some(self.ss),
                0x3E => seg_override = Some(self.ds),
                0xF2 => rep_prefix = 1,
                0xF3 => rep_prefix = 2,
                _ => break,
            }
            op = self.fetch8();
        }
        let _ = rep_prefix;

        let mut cyc = 4u32;

        match op {
            // ALU rm, r / r, rm / al, imm / ax, imm
            0x00..=0x3F if (op & 0x07) < 6 => {
                let alu_op = (op >> 3) & 7;
                let sub = op & 7;
                match sub {
                    0 => {
                        let m = self.fetch8();
                        let loc = self.decode_modrm(m, seg_override);
                        let lhs = self.read_rm8(loc);
                        let rhs = self.reg8(loc.reg());
                        let res = self.alu8(alu_op, lhs, rhs);
                        if alu_op != 7 {
                            self.write_rm8(loc, res);
                        }
                    }
                    1 => {
                        let m = self.fetch8();
                        let loc = self.decode_modrm(m, seg_override);
                        let lhs = self.read_rm16(loc);
                        let rhs = self.reg16(loc.reg());
                        let res = self.alu16(alu_op, lhs, rhs);
                        if alu_op != 7 {
                            self.write_rm16(loc, res);
                        }
                    }
                    2 => {
                        let m = self.fetch8();
                        let loc = self.decode_modrm(m, seg_override);
                        let lhs = self.reg8(loc.reg());
                        let rhs = self.read_rm8(loc);
                        let res = self.alu8(alu_op, lhs, rhs);
                        if alu_op != 7 {
                            self.set_reg8(loc.reg(), res);
                        }
                    }
                    3 => {
                        let m = self.fetch8();
                        let loc = self.decode_modrm(m, seg_override);
                        let lhs = self.reg16(loc.reg());
                        let rhs = self.read_rm16(loc);
                        let res = self.alu16(alu_op, lhs, rhs);
                        if alu_op != 7 {
                            self.set_reg16(loc.reg(), res);
                        }
                    }
                    4 => {
                        let imm = self.fetch8();
                        let res = self.alu8(alu_op, self.al(), imm);
                        if alu_op != 7 {
                            self.set_al(res);
                        }
                    }
                    _ => {
                        let imm = self.fetch16();
                        let res = self.alu16(alu_op, self.ax, imm);
                        if alu_op != 7 {
                            self.ax = res;
                        }
                    }
                }
            }
            0x06 | 0x0E | 0x16 | 0x1E => {
                let v = self.seg((op >> 3) & 3);
                self.push16(v);
                cyc = 10;
            }
            0x07 | 0x17 | 0x1F => {
                let v = self.pop16();
                self.set_seg((op >> 3) & 3, v);
                cyc = 8;
            }
            0x27 => {
                // DAA
                let old_al = self.al();
                let old_cf = self.flag(FL_CF);
                let mut al = old_al;
                if (al & 0x0F) > 9 || self.flag(FL_AF) {
                    let sum = al as u16 + 6;
                    al = sum as u8;
                    self.set_flag(FL_CF, old_cf || sum > 0xFF);
                    self.set_flag(FL_AF, true);
                } else {
                    self.set_flag(FL_AF, false);
                }
                if old_al > 0x99 || old_cf {
                    al = al.wrapping_add(0x60);
                    self.set_flag(FL_CF, true);
                }
                self.set_al(al);
                self.set_szp8(al);
            }
            0x2F => {
                // DAS
                let old_al = self.al();
                let old_cf = self.flag(FL_CF);
                let mut al = old_al;
                if (al & 0x0F) > 9 || self.flag(FL_AF) {
                    al = al.wrapping_sub(6);
                    self.set_flag(FL_AF, true);
                } else {
                    self.set_flag(FL_AF, false);
                }
                if old_al > 0x99 || old_cf {
                    al = al.wrapping_sub(0x60);
                    self.set_flag(FL_CF, true);
                }
                self.set_al(al);
                self.set_szp8(al);
            }
            0x37 => {
                // AAA
                if (self.al() & 0x0F) > 9 || self.flag(FL_AF) {
                    self.ax = self.ax.wrapping_add(0x0106);
                    self.set_flag(FL_AF, true);
                    self.set_flag(FL_CF, true);
                } else {
                    self.set_flag(FL_AF, false);
                    self.set_flag(FL_CF, false);
                }
                let al = self.al() & 0x0F;
                self.set_al(al);
            }
            0x3F => {
                // AAS
                if (self.al() & 0x0F) > 9 || self.flag(FL_AF) {
                    self.ax = self.ax.wrapping_sub(6);
                    self.set_ah(self.ah().wrapping_sub(1));
                    self.set_flag(FL_AF, true);
                    self.set_flag(FL_CF, true);
                } else {
                    self.set_flag(FL_AF, false);
                    self.set_flag(FL_CF, false);
                }
                let al = self.al() & 0x0F;
                self.set_al(al);
            }
            0x40..=0x47 => {
                let r = op & 7;
                let a = self.reg16(r);
                let res = a.wrapping_add(1);
                self.set_flag(FL_AF, ((a & 0xF) + 1) > 0xF);
                self.set_flag(FL_OF, a == 0x7FFF);
                self.set_szp16(res);
                self.set_reg16(r, res);
                cyc = 2;
            }
            0x48..=0x4F => {
                let r = op & 7;
                let a = self.reg16(r);
                let res = a.wrapping_sub(1);
                self.set_flag(FL_AF, (a & 0xF) == 0);
                self.set_flag(FL_OF, a == 0x8000);
                self.set_szp16(res);
                self.set_reg16(r, res);
                cyc = 2;
            }
            0x50..=0x57 => {
                let v = self.reg16(op & 7);
                self.push16(v);
                cyc = 11;
            }
            0x58..=0x5F => {
                let v = self.pop16();
                self.set_reg16(op & 7, v);
                cyc = 8;
            }
            0x70..=0x7F => {
                let rel = self.fetch8() as i8 as i16 as u16;
                if self.eval_cond(op & 0x0F) {
                    self.ip = self.ip.wrapping_add(rel);
                    cyc = 16;
                } else {
                    cyc = 4;
                }
            }
            0x80 | 0x82 => {
                let m = self.fetch8();
                let loc = self.decode_modrm(m, seg_override);
                let imm = self.fetch8();
                let lhs = self.read_rm8(loc);
                let res = self.alu8(loc.reg(), lhs, imm);
                if loc.reg() != 7 {
                    self.write_rm8(loc, res);
                }
            }
            0x81 => {
                let m = self.fetch8();
                let loc = self.decode_modrm(m, seg_override);
                let imm = self.fetch16();
                let lhs = self.read_rm16(loc);
                let res = self.alu16(loc.reg(), lhs, imm);
                if loc.reg() != 7 {
                    self.write_rm16(loc, res);
                }
            }
            0x83 => {
                let m = self.fetch8();
                let loc = self.decode_modrm(m, seg_override);
                let imm = (self.fetch8() as i8) as i16 as u16;
                let lhs = self.read_rm16(loc);
                let res = self.alu16(loc.reg(), lhs, imm);
                if loc.reg() != 7 {
                    self.write_rm16(loc, res);
                }
            }
            0x84 => {
                let m = self.fetch8();
                let loc = self.decode_modrm(m, seg_override);
                let res = self.read_rm8(loc) & self.reg8(loc.reg());
                self.set_flag(FL_CF, false);
                self.set_flag(FL_OF, false);
                self.set_szp8(res);
            }
            0x85 => {
                let m = self.fetch8();
                let loc = self.decode_modrm(m, seg_override);
                let res = self.read_rm16(loc) & self.reg16(loc.reg());
                self.set_flag(FL_CF, false);
                self.set_flag(FL_OF, false);
                self.set_szp16(res);
            }
            0x86 => {
                let m = self.fetch8();
                let loc = self.decode_modrm(m, seg_override);
                let a = self.read_rm8(loc);
                let b = self.reg8(loc.reg());
                self.write_rm8(loc, b);
                self.set_reg8(loc.reg(), a);
            }
            0x87 => {
                let m = self.fetch8();
                let loc = self.decode_modrm(m, seg_override);
                let a = self.read_rm16(loc);
                let b = self.reg16(loc.reg());
                self.write_rm16(loc, b);
                self.set_reg16(loc.reg(), a);
            }
            0x88 => {
                let m = self.fetch8();
                let loc = self.decode_modrm(m, seg_override);
                let v = self.reg8(loc.reg());
                self.write_rm8(loc, v);
            }
            0x89 => {
                let m = self.fetch8();
                let loc = self.decode_modrm(m, seg_override);
                let v = self.reg16(loc.reg());
                self.write_rm16(loc, v);
            }
            0x8A => {
                let m = self.fetch8();
                let loc = self.decode_modrm(m, seg_override);
                let v = self.read_rm8(loc);
                self.set_reg8(loc.reg(), v);
            }
            0x8B => {
                let m = self.fetch8();
                let loc = self.decode_modrm(m, seg_override);
                let v = self.read_rm16(loc);
                self.set_reg16(loc.reg(), v);
            }
            0x8C => {
                let m = self.fetch8();
                let loc = self.decode_modrm(m, seg_override);
                let v = self.seg(loc.reg());
                self.write_rm16(loc, v);
            }
            0x8D => {
                // LEA
                let m = self.fetch8();
                let loc = self.decode_modrm(m, seg_override);
                if let ModRmLoc::Mem { reg, off, .. } = loc {
                    self.set_reg16(reg, off);
                }
            }
            0x8E => {
                let m = self.fetch8();
                let loc = self.decode_modrm(m, seg_override);
                let v = self.read_rm16(loc);
                self.set_seg(loc.reg(), v);
            }
            0x8F => {
                let m = self.fetch8();
                let loc = self.decode_modrm(m, seg_override);
                let v = self.pop16();
                self.write_rm16(loc, v);
            }
            0x90 => cyc = 3, // NOP
            0x91..=0x97 => {
                let r = op & 7;
                let t = self.ax;
                self.ax = self.reg16(r);
                self.set_reg16(r, t);
            }
            0x98 => {
                self.ax = (self.al() as i8) as i16 as u16;
            }
            0x99 => {
                self.dx = if (self.ax & 0x8000) != 0 { 0xFFFF } else { 0 };
            }
            0x9C => {
                let f = self.flags;
                self.push16(f);
            }
            0x9D => {
                self.flags = self.pop16();
            }
            0xA0 => {
                let off = self.fetch16();
                let seg = seg_override.unwrap_or(self.ds);
                let v = self.read8(seg, off);
                self.set_al(v);
            }
            0xA1 => {
                let off = self.fetch16();
                let seg = seg_override.unwrap_or(self.ds);
                self.ax = self.read16(seg, off);
            }
            0xA2 => {
                let off = self.fetch16();
                let seg = seg_override.unwrap_or(self.ds);
                self.write8(seg, off, self.al());
            }
            0xA3 => {
                let off = self.fetch16();
                let seg = seg_override.unwrap_or(self.ds);
                self.write16(seg, off, self.ax);
            }
            0xA4 => {
                let seg = seg_override.unwrap_or(self.ds);
                let b = self.read8(seg, self.si);
                self.write8(self.es, self.di, b);
                let d = if self.flag(FL_DF) { -1i16 as u16 } else { 1 };
                self.si = self.si.wrapping_add(d);
                self.di = self.di.wrapping_add(d);
            }
            0xA5 => {
                let seg = seg_override.unwrap_or(self.ds);
                let w = self.read16(seg, self.si);
                self.write16(self.es, self.di, w);
                let d = if self.flag(FL_DF) { -2i16 as u16 } else { 2 };
                self.si = self.si.wrapping_add(d);
                self.di = self.di.wrapping_add(d);
            }
            0xAA => {
                self.write8(self.es, self.di, self.al());
                let d = if self.flag(FL_DF) { -1i16 as u16 } else { 1 };
                self.di = self.di.wrapping_add(d);
            }
            0xAC => {
                let seg = seg_override.unwrap_or(self.ds);
                let b = self.read8(seg, self.si);
                self.set_al(b);
                let d = if self.flag(FL_DF) { -1i16 as u16 } else { 1 };
                self.si = self.si.wrapping_add(d);
            }
            0xB0..=0xB7 => {
                let imm = self.fetch8();
                self.set_reg8(op & 7, imm);
                cyc = 4;
            }
            0xB8..=0xBF => {
                let imm = self.fetch16();
                self.set_reg16(op & 7, imm);
                cyc = 4;
            }
            0xC2 => {
                let pop_n = self.fetch16();
                self.ip = self.pop16();
                self.sp = self.sp.wrapping_add(pop_n);
                cyc = 16;
            }
            0xC3 => {
                self.ip = self.pop16();
                cyc = 16;
            }
            0xC6 => {
                let m = self.fetch8();
                let loc = self.decode_modrm(m, seg_override);
                let imm = self.fetch8();
                self.write_rm8(loc, imm);
            }
            0xC7 => {
                let m = self.fetch8();
                let loc = self.decode_modrm(m, seg_override);
                let imm = self.fetch16();
                self.write_rm16(loc, imm);
            }
            0xCB => {
                self.ip = self.pop16();
                self.cs = self.pop16();
            }
            0xCC => {
                bus.on_halt_or_int(self, Some(3));
            }
            0xCD => {
                let vec = self.fetch8();
                bus.on_halt_or_int(self, Some(vec));
            }
            0xD0..=0xD3 => {
                let m = self.fetch8();
                let loc = self.decode_modrm(m, seg_override);
                let count = if (op & 2) != 0 { (self.cx & 0x1F) as u8 } else { 1 };
                let is_16 = (op & 1) != 0;
                if !is_16 {
                    let mut v = self.read_rm8(loc);
                    for _ in 0..count {
                        let cf = self.flag(FL_CF);
                        match loc.reg() {
                            0 => {
                                self.set_flag(FL_CF, (v & 0x80) != 0);
                                v = v.rotate_left(1);
                            }
                            1 => {
                                self.set_flag(FL_CF, (v & 0x01) != 0);
                                v = v.rotate_right(1);
                            }
                            2 => {
                                let new_cf = (v & 0x80) != 0;
                                v = (v << 1) | if cf { 1 } else { 0 };
                                self.set_flag(FL_CF, new_cf);
                            }
                            3 => {
                                let new_cf = (v & 0x01) != 0;
                                v = (v >> 1) | if cf { 0x80 } else { 0 };
                                self.set_flag(FL_CF, new_cf);
                            }
                            4 => {
                                self.set_flag(FL_CF, (v & 0x80) != 0);
                                v <<= 1;
                                self.set_szp8(v);
                            }
                            5 => {
                                self.set_flag(FL_CF, (v & 0x01) != 0);
                                v >>= 1;
                                self.set_szp8(v);
                            }
                            7 => {
                                self.set_flag(FL_CF, (v & 0x01) != 0);
                                v = ((v as i8) >> 1) as u8;
                                self.set_szp8(v);
                            }
                            _ => {}
                        }
                    }
                    self.write_rm8(loc, v);
                } else {
                    let mut v = self.read_rm16(loc);
                    for _ in 0..count {
                        let cf = self.flag(FL_CF);
                        match loc.reg() {
                            0 => {
                                self.set_flag(FL_CF, (v & 0x8000) != 0);
                                v = v.rotate_left(1);
                            }
                            1 => {
                                self.set_flag(FL_CF, (v & 0x0001) != 0);
                                v = v.rotate_right(1);
                            }
                            2 => {
                                let new_cf = (v & 0x8000) != 0;
                                v = (v << 1) | if cf { 1 } else { 0 };
                                self.set_flag(FL_CF, new_cf);
                            }
                            3 => {
                                let new_cf = (v & 0x0001) != 0;
                                v = (v >> 1) | if cf { 0x8000 } else { 0 };
                                self.set_flag(FL_CF, new_cf);
                            }
                            4 => {
                                self.set_flag(FL_CF, (v & 0x8000) != 0);
                                v <<= 1;
                                self.set_szp16(v);
                            }
                            5 => {
                                self.set_flag(FL_CF, (v & 0x0001) != 0);
                                v >>= 1;
                                self.set_szp16(v);
                            }
                            7 => {
                                self.set_flag(FL_CF, (v & 0x0001) != 0);
                                v = ((v as i16) >> 1) as u16;
                                self.set_szp16(v);
                            }
                            _ => {}
                        }
                    }
                    self.write_rm16(loc, v);
                }
            }
            0xD7 => {
                // XLAT
                let seg = seg_override.unwrap_or(self.ds);
                let v = self.read8(seg, self.bx.wrapping_add(self.al() as u16));
                self.set_al(v);
            }
            0xE0 => {
                let rel = self.fetch8() as i8 as i16 as u16;
                self.cx = self.cx.wrapping_sub(1);
                if self.cx != 0 && !self.flag(FL_ZF) {
                    self.ip = self.ip.wrapping_add(rel);
                }
                cyc = 17;
            }
            0xE1 => {
                let rel = self.fetch8() as i8 as i16 as u16;
                self.cx = self.cx.wrapping_sub(1);
                if self.cx != 0 && self.flag(FL_ZF) {
                    self.ip = self.ip.wrapping_add(rel);
                }
                cyc = 17;
            }
            0xE2 => {
                let rel = self.fetch8() as i8 as i16 as u16;
                self.cx = self.cx.wrapping_sub(1);
                if self.cx != 0 {
                    self.ip = self.ip.wrapping_add(rel);
                }
                cyc = 17;
            }
            0xE3 => {
                let rel = self.fetch8() as i8 as i16 as u16;
                if self.cx == 0 {
                    self.ip = self.ip.wrapping_add(rel);
                }
                cyc = 18;
            }
            0xE4 => {
                let port = self.fetch8() as u16;
                let v = bus.port_in_8(port, self.cycles);
                self.set_al(v);
                cyc = 10;
            }
            0xE5 => {
                let port = self.fetch8() as u16;
                let lo = bus.port_in_8(port, self.cycles) as u16;
                let hi = bus.port_in_8(port.wrapping_add(1), self.cycles) as u16;
                self.ax = (hi << 8) | lo;
                cyc = 10;
            }
            0xE6 => {
                let port = self.fetch8() as u16;
                bus.port_out_8(port, self.al(), self.cycles);
                cyc = 10;
            }
            0xE7 => {
                let port = self.fetch8() as u16;
                bus.port_out_8(port, self.al(), self.cycles);
                bus.port_out_8(port.wrapping_add(1), self.ah(), self.cycles);
                cyc = 10;
            }
            0xE8 => {
                // CALL rel16
                let rel = self.fetch16();
                let ret_ip = self.ip;
                self.push16(ret_ip);
                self.ip = self.ip.wrapping_add(rel);
                cyc = 19;
            }
            0xE9 => {
                // JMP rel16
                let rel = self.fetch16();
                self.ip = self.ip.wrapping_add(rel);
                cyc = 15;
            }
            0xEB => {
                // JMP rel8
                let rel = (self.fetch8() as i8) as i16 as u16;
                self.ip = self.ip.wrapping_add(rel);
                cyc = 15;
            }
            0xEC => {
                let v = bus.port_in_8(self.dx, self.cycles);
                self.set_al(v);
                cyc = 8;
            }
            0xEE => {
                bus.port_out_8(self.dx, self.al(), self.cycles);
                cyc = 8;
            }
            0xF4 => {
                self.halted = true;
                bus.on_halt_or_int(self, None);
            }
            0xF5 => {
                let cf = self.flag(FL_CF);
                self.set_flag(FL_CF, !cf);
            }
            0xF6 => {
                let m = self.fetch8();
                let loc = self.decode_modrm(m, seg_override);
                let v = self.read_rm8(loc);
                match loc.reg() {
                    0 => {
                        let imm = self.fetch8();
                        let res = v & imm;
                        self.set_flag(FL_CF, false);
                        self.set_flag(FL_OF, false);
                        self.set_szp8(res);
                    }
                    2 => self.write_rm8(loc, !v),
                    3 => {
                        let res = self.alu8(5, 0, v);
                        self.set_flag(FL_CF, v != 0);
                        self.write_rm8(loc, res);
                    }
                    4 => {
                        let prod = (self.al() as u16) * (v as u16);
                        self.ax = prod;
                        let hi_nz = (prod >> 8) != 0;
                        self.set_flag(FL_CF, hi_nz);
                        self.set_flag(FL_OF, hi_nz);
                    }
                    5 => {
                        let prod = ((self.al() as i8) as i16) * ((v as i8) as i16);
                        self.ax = prod as u16;
                    }
                    6 => {
                        if v == 0 {
                            return Err("8086 Divide by zero".into());
                        }
                        let q = self.ax / (v as u16);
                        let r = self.ax % (v as u16);
                        self.set_al(q as u8);
                        self.set_ah(r as u8);
                    }
                    _ => return Err("Unsupported F6 subopcode".into()),
                }
            }
            0xF7 => {
                let m = self.fetch8();
                let loc = self.decode_modrm(m, seg_override);
                let v = self.read_rm16(loc);
                match loc.reg() {
                    0 => {
                        let imm = self.fetch16();
                        let res = v & imm;
                        self.set_flag(FL_CF, false);
                        self.set_flag(FL_OF, false);
                        self.set_szp16(res);
                    }
                    2 => self.write_rm16(loc, !v),
                    3 => {
                        let res = self.alu16(5, 0, v);
                        self.set_flag(FL_CF, v != 0);
                        self.write_rm16(loc, res);
                    }
                    4 => {
                        let prod = (self.ax as u32) * (v as u32);
                        self.ax = (prod & 0xFFFF) as u16;
                        self.dx = (prod >> 16) as u16;
                        let hi_nz = self.dx != 0;
                        self.set_flag(FL_CF, hi_nz);
                        self.set_flag(FL_OF, hi_nz);
                    }
                    5 => {
                        let prod = ((self.ax as i16) as i32) * ((v as i16) as i32);
                        self.ax = (prod & 0xFFFF) as u16;
                        self.dx = ((prod >> 16) & 0xFFFF) as u16;
                    }
                    6 => {
                        if v == 0 {
                            return Err("8086 Divide by zero".into());
                        }
                        let dvd = ((self.dx as u32) << 16) | (self.ax as u32);
                        self.ax = (dvd / (v as u32)) as u16;
                        self.dx = (dvd % (v as u32)) as u16;
                    }
                    _ => return Err("Unsupported F7 subopcode".into()),
                }
            }
            0xF8 => self.set_flag(FL_CF, false),
            0xF9 => self.set_flag(FL_CF, true),
            0xFA => self.set_flag(FL_IF, false),
            0xFB => self.set_flag(FL_IF, true),
            0xFC => self.set_flag(FL_DF, false),
            0xFD => self.set_flag(FL_DF, true),
            0xFE => {
                let m = self.fetch8();
                let loc = self.decode_modrm(m, seg_override);
                let v = self.read_rm8(loc);
                let res = if loc.reg() == 0 {
                    v.wrapping_add(1)
                } else {
                    v.wrapping_sub(1)
                };
                self.set_szp8(res);
                self.write_rm8(loc, res);
            }
            0xFF => {
                let m = self.fetch8();
                let loc = self.decode_modrm(m, seg_override);
                let v = self.read_rm16(loc);
                match loc.reg() {
                    0 => {
                        let res = v.wrapping_add(1);
                        self.set_szp16(res);
                        self.write_rm16(loc, res);
                    }
                    1 => {
                        let res = v.wrapping_sub(1);
                        self.set_szp16(res);
                        self.write_rm16(loc, res);
                    }
                    2 => {
                        let ret_ip = self.ip;
                        self.push16(ret_ip);
                        self.ip = v;
                    }
                    4 => self.ip = v,
                    6 => self.push16(v),
                    _ => return Err("Unsupported FF subopcode".into()),
                }
            }
            other => {
                return Err(format!("Unsupported 8086 opcode {:02X}H at {:04X}:{:04X}", other, self.cs, self.ip.wrapping_sub(1)));
            }
        }

        self.cycles += cyc as u64;
        Ok(cyc)
    }
}

#[derive(Debug, Clone, Copy)]
enum ModRmLoc {
    Reg { reg: u8, rm: u8 },
    Mem { reg: u8, seg: u16, off: u16 },
}

impl ModRmLoc {
    fn reg(&self) -> u8 {
        match *self {
            ModRmLoc::Reg { reg, .. } | ModRmLoc::Mem { reg, .. } => reg,
        }
    }
}
