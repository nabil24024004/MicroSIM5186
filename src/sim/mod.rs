pub mod cpu8051;
pub mod cpu8086;
pub mod peripherals;
pub mod ppi8255;

use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum ChipKind {
    Mda8086,
    Mda8051,
}

impl ChipKind {
    pub fn display_name(self) -> &'static str {
        match self {
            ChipKind::Mda8086 => "MDA-8086 (16-bit Microprocessor)",
            ChipKind::Mda8051 => "MDA-8051 / WinEMS51 (8-bit Microcontroller)",
        }
    }

    pub fn short_name(self) -> &'static str {
        match self {
            ChipKind::Mda8086 => "MDA-8086",
            ChipKind::Mda8051 => "MDA-8051",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum KitMode {
    Kit,
    Pc,
}

impl KitMode {
    pub fn label(self) -> &'static str {
        match self {
            KitMode::Kit => "KIT (Machine Code)",
            KitMode::Pc => "PC (Serial Monitor)",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RunState {
    Stopped,
    Running,
    Paused,
    MonitorWaiting,
    Fault(String),
}

impl RunState {
    pub fn is_running(&self) -> bool {
        matches!(self, RunState::Running)
    }

    pub fn label(&self) -> String {
        match self {
            RunState::Stopped => "STOPPED".to_string(),
            RunState::Running => "RUNNING".to_string(),
            RunState::Paused => "PAUSED".to_string(),
            RunState::MonitorWaiting => "MONITOR READY".to_string(),
            RunState::Fault(e) => format!("FAULT: {}", e),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    pub line: usize,
    pub message: String,
    pub is_warning: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListingLine {
    pub addr: u16,
    pub bytes: Vec<u8>,
    pub line: usize,
    pub source: String,
}

#[derive(Debug, Clone, Default)]
pub struct BreakpointSet {
    pub break_lines: HashSet<usize>,
    pub break_addrs: HashSet<u16>,
    pub line_to_addr: HashMap<usize, u16>,
    pub addr_to_line: HashMap<u16, usize>,
}

impl BreakpointSet {
    pub fn set_mapping(
        &mut self,
        line_to_addr: HashMap<usize, u16>,
        addr_to_line: HashMap<u16, usize>,
    ) {
        self.line_to_addr = line_to_addr;
        self.addr_to_line = addr_to_line;
        self.rebuild_addrs();
    }

    pub fn toggle_line(&mut self, line: usize) {
        if !self.break_lines.remove(&line) {
            self.break_lines.insert(line);
        }
        self.rebuild_addrs();
    }

    pub fn has_line(&self, line: usize) -> bool {
        self.break_lines.contains(&line)
    }

    pub fn has_addr(&self, addr: u16) -> bool {
        self.break_addrs.contains(&addr)
    }

    pub fn line_for_addr(&self, addr: u16) -> Option<usize> {
        self.addr_to_line.get(&addr).copied()
    }

    pub fn clear(&mut self) {
        self.break_lines.clear();
        self.break_addrs.clear();
    }

    fn rebuild_addrs(&mut self) {
        self.break_addrs.clear();
        for &line in &self.break_lines {
            if let Some(&addr) = self.line_to_addr.get(&line) {
                self.break_addrs.insert(addr);
            }
        }
    }
}

/// Tracks digital toggle edges on the speaker port to estimate frequency in Hz.
#[derive(Debug, Clone)]
pub struct SpeakerTracker {
    pub last_byte: u8,
    pub last_toggle_cycle: u64,
    pub estimated_hz: f32,
    pub active_ttl: f32,
    pub total_toggles: u64,
}

impl Default for SpeakerTracker {
    fn default() -> Self {
        Self {
            last_byte: 0,
            last_toggle_cycle: 0,
            estimated_hz: 0.0,
            active_ttl: 0.0,
            total_toggles: 0,
        }
    }
}

impl SpeakerTracker {
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    /// Record a write or toggle pulse on the speaker I/O port.
    pub fn record_write(&mut self, val: u8, cpu_cycle: u64, clock_hz: f64, always_toggle: bool) {
        if always_toggle || (val & 0x01) != (self.last_byte & 0x01) {
            self.record_edge(cpu_cycle, clock_hz);
        }
        self.last_byte = val;
    }

    pub fn record_edge(&mut self, cpu_cycle: u64, clock_hz: f64) {
        self.total_toggles += 1;
        if self.last_toggle_cycle > 0 && cpu_cycle > self.last_toggle_cycle {
            let dc = (cpu_cycle - self.last_toggle_cycle) as f64;
            let half_period_sec = dc / clock_hz.max(1.0);
            if half_period_sec > 0.0 && half_period_sec < 0.25 {
                let freq = (1.0 / (2.0 * half_period_sec)) as f32;
                self.estimated_hz = freq.clamp(80.0, 6000.0);
                self.active_ttl = 0.14;
            }
        } else {
            // Single click/chirp on initial toggle
            self.estimated_hz = 680.0;
            self.active_ttl = 0.08;
        }
        self.last_toggle_cycle = cpu_cycle;
    }

    pub fn decay(&mut self, dt_sec: f32) {
        if self.active_ttl > 0.0 {
            self.active_ttl = (self.active_ttl - dt_sec).max(0.0);
            if self.active_ttl <= 0.0 {
                self.estimated_hz = 0.0;
            }
        }
    }

    pub fn is_active(&self) -> bool {
        self.active_ttl > 0.0 && self.estimated_hz >= 60.0
    }
}
