/// Intel 8255A Programmable Peripheral Interface (PPI) emulation.
///
/// Used by both:
/// - MDA-8086: CS1 (18H/1AH/1CH/1EH) for Dot Matrix & ADC, CS2 (19H/1BH/1DH/1FH) for LED/7-Seg/Stepper
/// - MDA-8051: U32/U29 (C008H-C00BH for LCD/Writer, C014H-C017H for Dot Matrix)
#[derive(Debug, Clone)]
pub struct Ppi8255 {
    pub name: &'static str,
    pub port_a: u8,
    pub port_b: u8,
    pub port_c: u8,
    pub in_a: u8,
    pub in_b: u8,
    pub in_c: u8,
    pub control_word: u8,
}

#[derive(Debug, Clone)]
pub struct PpiDecodedStatus {
    pub name: &'static str,
    pub control_word: u8,
    pub group_a_mode: u8,
    pub group_b_mode: u8,
    pub pa_is_input: bool,
    pub pb_is_input: bool,
    pub pcu_is_input: bool,
    pub pcl_is_input: bool,
    pub port_a: u8,
    pub port_b: u8,
    pub port_c: u8,
}

impl Ppi8255 {
    pub fn new(name: &'static str) -> Self {
        Self {
            name,
            port_a: 0x00,
            port_b: 0x00,
            port_c: 0x00,
            in_a: 0xFF,
            in_b: 0xFF,
            in_c: 0xFF,
            // Default hardware reset state: Mode 0, all ports Input
            control_word: 0x9B,
        }
    }

    pub fn reset(&mut self) {
        self.port_a = 0x00;
        self.port_b = 0x00;
        self.port_c = 0x00;
        self.in_a = 0xFF;
        self.in_b = 0xFF;
        self.in_c = 0xFF;
        self.control_word = 0x9B;
    }

    pub fn port_a_is_input(&self) -> bool {
        self.control_word & 0x10 != 0
    }

    pub fn port_b_is_input(&self) -> bool {
        self.control_word & 0x02 != 0
    }

    pub fn port_c_upper_is_input(&self) -> bool {
        self.control_word & 0x08 != 0
    }

    pub fn port_c_lower_is_input(&self) -> bool {
        self.control_word & 0x01 != 0
    }

    pub fn group_a_mode(&self) -> u8 {
        let m = (self.control_word >> 5) & 0x03;
        if m >= 2 { 2 } else { m }
    }

    pub fn group_b_mode(&self) -> u8 {
        (self.control_word >> 2) & 0x01
    }

    pub fn write_control(&mut self, val: u8) {
        if val & 0x80 != 0 {
            // I/O Mode Set
            self.control_word = val;
            self.port_a = 0;
            self.port_b = 0;
            self.port_c = 0;
        } else {
            // Bit Set/Reset (BSR) Mode on Port C
            let bit = (val >> 1) & 0x07;
            if val & 0x01 != 0 {
                self.port_c |= 1 << bit;
            } else {
                self.port_c &= !(1 << bit);
            }
        }
    }

    pub fn read_port(&self, idx: u8) -> u8 {
        match idx & 0x03 {
            0 => {
                if self.port_a_is_input() {
                    self.in_a
                } else {
                    self.port_a
                }
            }
            1 => {
                if self.port_b_is_input() {
                    self.in_b
                } else {
                    self.port_b
                }
            }
            2 => {
                let upper = if self.port_c_upper_is_input() {
                    self.in_c & 0xF0
                } else {
                    self.port_c & 0xF0
                };
                let lower = if self.port_c_lower_is_input() {
                    self.in_c & 0x0F
                } else {
                    self.port_c & 0x0F
                };
                upper | lower
            }
            _ => self.control_word,
        }
    }

    pub fn write_port(&mut self, idx: u8, val: u8) {
        match idx & 0x03 {
            0 => self.port_a = val,
            1 => self.port_b = val,
            2 => self.port_c = val,
            _ => self.write_control(val),
        }
    }

    pub fn effective_a(&self) -> u8 {
        if self.port_a_is_input() {
            self.in_a
        } else {
            self.port_a
        }
    }

    pub fn effective_b(&self) -> u8 {
        if self.port_b_is_input() {
            self.in_b
        } else {
            self.port_b
        }
    }

    pub fn effective_c(&self) -> u8 {
        self.read_port(2)
    }

    pub fn decoded_status(&self) -> PpiDecodedStatus {
        PpiDecodedStatus {
            name: self.name,
            control_word: self.control_word,
            group_a_mode: self.group_a_mode(),
            group_b_mode: self.group_b_mode(),
            pa_is_input: self.port_a_is_input(),
            pb_is_input: self.port_b_is_input(),
            pcu_is_input: self.port_c_upper_is_input(),
            pcl_is_input: self.port_c_lower_is_input(),
            port_a: self.effective_a(),
            port_b: self.effective_b(),
            port_c: self.effective_c(),
        }
    }
}
