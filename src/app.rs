use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use eframe::egui::{self, Color32, Margin, Stroke, Vec2};

use crate::audio::SpeakerAudio;
use crate::manuals::homework::{HomeworkId, HomeworkResult};
use crate::manuals::tutor::GuidedTutor;
use crate::manuals::{
    all_experiments, build_initial_pdf_library, AutoWirePreset, Experiment, PdfDocumentEntry,
};
use crate::pdf::PdfEngine;
use crate::sim::cpu8051::kit::Mda8051Kit;
use crate::sim::cpu8051::{CLOCK_HZ_8051, SFR_P1};
use crate::sim::cpu8086::kit::Mda8086Kit;
use crate::sim::cpu8086::CLOCK_HZ_8086;
use crate::sim::{ChipKind, Diagnostic, KitMode, RunState};
use crate::ui::board_8051::draw_board_8051;
use crate::ui::board_8086::draw_board_8086;
use crate::ui::editor::{draw_code_editor, EditorAction};
use crate::ui::inspector::{
    draw_memory_8051, draw_memory_8086, draw_ppi_inspector, draw_registers_8051,
    draw_registers_8086, MemRegion8051, PrevRegs8051, PrevRegs8086,
};
use crate::ui::manuals_panel::{
    draw_homework_panel, draw_lab_guide_panel, draw_pdf_viewer_panel, GuideAction, PdfPanelAction,
    PdfViewerState,
};
use crate::ui::terminal::draw_terminal;
use crate::ui::theme::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DocsTab {
    LabGuide,
    PdfViewer,
    Homework,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InspectorTab {
    Registers,
    Memory,
    Ppi8255,
}

pub struct MicoSimApp {
    pub active_chip: ChipKind,
    pub kit86: Mda8086Kit,
    pub kit51: Mda8051Kit,
    pub code_8086: String,
    pub code_8051: String,
    pub diag_8086: Vec<Diagnostic>,
    pub diag_8051: Vec<Diagnostic>,
    pub term_input_8086: String,
    pub term_input_8051: String,
    pub experiments: Vec<Experiment>,
    pub active_exp_8086: usize,
    pub active_exp_8051: usize,
    pub docs_window_open: bool,
    pub docs_tab: DocsTab,
    pub inspector_tab: InspectorTab,
    pub bottom_panel_open: bool,
    pub mem_region_51: MemRegion8051,
    pub mem_addr_input_51: String,
    pub mem_base_51: u16,
    pub mem_addr_input_86: String,
    pub mem_base_86: u16,
    pub prev_regs_51: PrevRegs8051,
    pub prev_regs_86: PrevRegs8086,
    pub sim_speed: f32,
    pub audio_muted: bool,
    pub audio: SpeakerAudio,
    pub tutor: GuidedTutor,
    pub pdf_docs: Vec<PdfDocumentEntry>,
    pub pdf_state: PdfViewerState,
    pub pdf_engine: PdfEngine,
    pub hw_results: HashMap<HomeworkId, HomeworkResult>,
    pub status_msg: String,
    pub last_tick: Instant,
    pub show_about_modal: bool,
    pub copy_feedback_until: f64,
    pub last_asm_src_8086: String,
    pub last_asm_src_8051: String,
    pub right_panel_width: f32,
    pub editor_split_ratio: f32,
    pub last_board_height_8051: f32,
    pub last_board_height_8086: f32,
    pub scroll_to_top_frames: u8,
    pub exiting: bool,
}

impl Default for MicoSimApp {
    fn default() -> Self {
        let experiments = all_experiments();
        let exp86_idx = experiments
            .iter()
            .position(|e| e.id == "8086_exp02")
            .unwrap_or(0);
        let exp51_idx = experiments
            .iter()
            .position(|e| e.id == "8051_exp01")
            .unwrap_or(0);

        let code_8086 = experiments[exp86_idx].template_code.to_string();
        let code_8051 = experiments[exp51_idx].template_code.to_string();
        let pdf_docs = build_initial_pdf_library(&experiments);

        let mut app = Self {
            active_chip: ChipKind::Mda8051,
            kit86: Mda8086Kit::default(),
            kit51: Mda8051Kit::default(),
            code_8086,
            code_8051,
            diag_8086: Vec::new(),
            diag_8051: Vec::new(),
            term_input_8086: String::new(),
            term_input_8051: String::new(),
            experiments,
            active_exp_8086: exp86_idx,
            active_exp_8051: exp51_idx,
            docs_window_open: false,
            docs_tab: DocsTab::LabGuide,
            inspector_tab: InspectorTab::Registers,
            bottom_panel_open: false,
            mem_region_51: MemRegion8051::InternalRam,
            mem_addr_input_51: "2000".to_string(),
            mem_base_51: 0x2000,
            mem_addr_input_86: "1000".to_string(),
            mem_base_86: 0x1000,
            prev_regs_51: PrevRegs8051::default(),
            prev_regs_86: PrevRegs8086::default(),
            sim_speed: 1.0,
            audio_muted: false,
            audio: SpeakerAudio::new(),
            tutor: GuidedTutor::default(),
            pdf_docs,
            pdf_state: PdfViewerState::default(),
            pdf_engine: PdfEngine::new(),
            hw_results: HashMap::new(),
            status_msg: "Welcome to MicoSIM5186! Open Lab Guide / PDF Viewer above or press AL to Assemble & Load.".to_string(),
            last_tick: Instant::now(),
            show_about_modal: false,
            copy_feedback_until: 0.0,
            last_asm_src_8086: String::new(),
            last_asm_src_8051: String::new(),
            right_panel_width: 520.0,
            editor_split_ratio: 0.62,
            last_board_height_8051: 640.0,
            last_board_height_8086: 640.0,
            scroll_to_top_frames: 0,
            exiting: false,
        };
        app.snapshot_regs();
        app
    }
}

impl MicoSimApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        apply_retro_winide_style(&cc.egui_ctx);
        Self::default()
    }

    fn snapshot_regs(&mut self) {
        self.prev_regs_51 = PrevRegs8051 {
            a: self.kit51.cpu.acc(),
            b: self.kit51.cpu.b_reg(),
            psw: self.kit51.cpu.psw(),
            sp: self.kit51.cpu.sp(),
            dptr: self.kit51.cpu.dptr(),
            pc: self.kit51.cpu.pc,
            p1: self.kit51.cpu.read_sfr(SFR_P1),
            r: core::array::from_fn(|i| self.kit51.cpu.read_rn(i as u8)),
        };
        self.prev_regs_86 = PrevRegs8086 {
            ax: self.kit86.cpu.ax,
            bx: self.kit86.cpu.bx,
            cx: self.kit86.cpu.cx,
            dx: self.kit86.cpu.dx,
            si: self.kit86.cpu.si,
            di: self.kit86.cpu.di,
            bp: self.kit86.cpu.bp,
            sp: self.kit86.cpu.sp,
            cs: self.kit86.cpu.cs,
            ds: self.kit86.cpu.ds,
            es: self.kit86.cpu.es,
            ss: self.kit86.cpu.ss,
            ip: self.kit86.cpu.ip,
            flags: self.kit86.cpu.flags,
        };
    }

    fn active_exp_index(&self) -> usize {
        match self.active_chip {
            ChipKind::Mda8086 => self.active_exp_8086,
            ChipKind::Mda8051 => self.active_exp_51_idx(),
        }
    }

    fn active_exp_51_idx(&self) -> usize {
        self.active_exp_8051
    }

    fn assemble_active(&mut self) {
        match self.active_chip {
            ChipKind::Mda8086 => {
                let res = self.kit86.assemble_and_load(&self.code_8086);
                let mut d = res.errors.clone();
                d.extend(res.warnings.clone());
                self.diag_8086 = d;
                if res.ok() {
                    self.last_asm_src_8086 = self.code_8086.clone();
                    self.status_msg = format!(
                        "8086 AL OK: {} bytes loaded at {:04X}H.",
                        res.bytes.len(),
                        res.origin
                    );
                } else {
                    self.status_msg = format!(
                        "8086 Assembly failed ({} errors). Check editor diagnostics.",
                        res.errors.len()
                    );
                }
            }
            ChipKind::Mda8051 => {
                let res = self.kit51.assemble_and_load(&self.code_8051);
                let mut d = res.errors.clone();
                d.extend(res.warnings.clone());
                self.diag_8051 = d;
                if res.ok() {
                    self.last_asm_src_8051 = self.code_8051.clone();
                    self.status_msg = format!(
                        "8051 AL OK: {} bytes loaded at {:04X}H.",
                        res.bytes.len(),
                        res.origin
                    );
                } else {
                    self.status_msg = format!(
                        "8051 Assembly failed ({} errors). Check editor diagnostics.",
                        res.errors.len()
                    );
                }
            }
        }
    }

    fn run_active(&mut self) {
        match self.active_chip {
            ChipKind::Mda8086 => {
                let switched_from_kit = self.kit86.mode == KitMode::Kit;
                if switched_from_kit {
                    self.kit86.set_mode(KitMode::Pc);
                    self.kit86.terminal_lines.push(
                        "[Auto] Switched MDA-8086 from KIT mode to PC (Serial Monitor) mode."
                            .to_string(),
                    );
                }
                if self.kit86.last_asm.is_none() || self.last_asm_src_8086 != self.code_8086 {
                    self.assemble_active();
                    if !self.diag_8086.iter().all(|d| d.is_warning) {
                        return;
                    }
                }
                self.kit86.cpu.halted = false;
                self.kit86.run_state = RunState::Running;
                self.status_msg = if switched_from_kit {
                    "Switched MDA-8086 to PC mode and running...".to_string()
                } else {
                    "MDA-8086 running...".to_string()
                };
            }
            ChipKind::Mda8051 => {
                let switched_from_kit = self.kit51.mode == KitMode::Kit;
                if switched_from_kit {
                    self.kit51.set_mode(KitMode::Pc);
                    self.kit51.terminal_lines.push(
                        "[Auto] Switched MDA-8051 from KIT mode to PC (Serial Monitor) mode."
                            .to_string(),
                    );
                }
                if self.kit51.last_asm.is_none() || self.last_asm_src_8051 != self.code_8051 {
                    self.assemble_active();
                    if !self.diag_8051.iter().all(|d| d.is_warning) {
                        return;
                    }
                }
                self.kit51.run_state = RunState::Running;
                self.status_msg = if switched_from_kit {
                    "Switched MDA-8051 to PC mode and running...".to_string()
                } else {
                    "MDA-8051 running...".to_string()
                };
            }
        }
    }

    fn pause_active(&mut self) {
        match self.active_chip {
            ChipKind::Mda8086 => {
                self.kit86.run_state = RunState::Paused;
                self.status_msg = format!("MDA-8086 paused at {:04X}:{:04X}", self.kit86.cpu.cs, self.kit86.cpu.ip);
            }
            ChipKind::Mda8051 => {
                self.kit51.run_state = RunState::Paused;
                self.status_msg = format!("MDA-8051 paused at {:04X}H", self.kit51.cpu.pc);
            }
        }
    }

    fn step_active(&mut self) {
        self.snapshot_regs();
        match self.active_chip {
            ChipKind::Mda8086 => {
                if self.kit86.mode == KitMode::Kit {
                    self.kit86.press_key(crate::sim::cpu8086::kit::Key8086::Stp);
                } else {
                    if self.kit86.last_asm.is_none() {
                        self.assemble_active();
                    }
                    self.kit86.step_one();
                }
                self.status_msg = format!("8086 stepped -> IP={:04X}H", self.kit86.cpu.ip);
            }
            ChipKind::Mda8051 => {
                if self.kit51.mode == KitMode::Kit {
                    self.kit51.press_key(crate::sim::cpu8051::kit::Key8051::Stp);
                } else {
                    if self.kit51.last_asm.is_none() {
                        self.assemble_active();
                    }
                    self.kit51.step_one();
                }
                self.status_msg = format!("8051 stepped -> PC={:04X}H", self.kit51.cpu.pc);
            }
        }
    }

    fn reset_active(&mut self) {
        self.snapshot_regs();
        match self.active_chip {
            ChipKind::Mda8086 => {
                self.kit86.hard_reset();
                self.status_msg = "MDA-8086 hardware reset.".to_string();
            }
            ChipKind::Mda8051 => {
                self.kit51.hard_reset();
                self.status_msg = "MDA-8051 hardware reset.".to_string();
            }
        }
    }

    fn apply_auto_wire(&mut self, exp_idx: usize) {
        let Some(exp) = self.experiments.get(exp_idx).cloned() else {
            return;
        };
        match exp.auto_wire {
            AutoWirePreset::None => {}
            AutoWirePreset::Mda8051Exp01 => {
                self.kit51.power_on = true;
                self.kit51.cable_ja_jb = true;
                self.kit51.cable_jb_jc = false;
                self.kit51.cable_jd_stepper = false;
                self.kit51.set_mode(KitMode::Kit);
                self.tutor.on_8051_kit_mode(true);
            }
            AutoWirePreset::Mda8051Exp02DipLed => {
                self.kit51.power_on = true;
                self.kit51.cable_ja_jb = true;
                self.kit51.cable_jb_jc = false;
                self.kit51.cable_jd_stepper = false;
                self.kit51.set_mode(KitMode::Pc);
            }
            AutoWirePreset::Mda8051Exp03DcMotor => {
                self.kit51.power_on = true;
                self.kit51.cable_jb_jc = true;
                self.kit51.cable_ja_jb = false;
                self.kit51.cable_jd_stepper = false;
                self.kit51.switch_p0_12v = true;
                self.kit51.switch_p1_12v = true;
                self.kit51.set_mode(KitMode::Pc);
                self.kit51.sync_power_flags();
            }
            AutoWirePreset::Mda8051DotMatrix | AutoWirePreset::Mda8051AdcSpeaker => {
                self.kit51.power_on = true;
                self.kit51.set_mode(KitMode::Pc);
            }
            AutoWirePreset::Mda8051Stepper => {
                self.kit51.power_on = true;
                self.kit51.cable_jd_stepper = true;
                self.kit51.cable_ja_jb = false;
                self.kit51.cable_jb_jc = false;
                self.kit51.set_mode(KitMode::Pc);
            }
            AutoWirePreset::Mda8086ManualKit => {
                self.kit86.power_on = true;
                self.kit86.cable_p3_led_7seg = true;
                self.kit86.set_mode(KitMode::Kit);
                self.tutor.on_8086_kit_mode(true);
            }
            AutoWirePreset::Mda8086PortBAndFnd => {
                self.kit86.power_on = true;
                self.kit86.cable_p3_led_7seg = true;
                self.kit86.set_mode(KitMode::Pc);
            }
            AutoWirePreset::Mda8086DotAndAdc => {
                self.kit86.power_on = true;
                self.kit86.cable_p3_led_7seg = true;
                self.kit86.cable_dot_adc = true;
                self.kit86.set_mode(KitMode::Pc);
            }
        }
        self.status_msg = format!("Auto-wired board for {}.", exp.number);
    }

    fn select_and_load_experiment(&mut self, idx: usize, load_code: bool) {
        let Some(exp) = self.experiments.get(idx).cloned() else {
            return;
        };
        self.active_chip = exp.chip;
        match exp.chip {
            ChipKind::Mda8086 => {
                self.active_exp_8086 = idx;
                if load_code {
                    self.code_8086 = exp.template_code.to_string();
                    self.diag_8086.clear();
                    self.kit86.last_asm = None;
                }
            }
            ChipKind::Mda8051 => {
                self.active_exp_8051 = idx;
                if load_code {
                    self.code_8051 = exp.template_code.to_string();
                    self.diag_8051.clear();
                    self.kit51.last_asm = None;
                }
            }
        }
        if load_code {
            self.apply_auto_wire(idx);
            self.status_msg = format!("Loaded template & wired kit for {} ({}).", exp.number, exp.chip.short_name());
        }
    }

    fn start_tutor_for_exp(&mut self, idx: usize) {
        if let Some(exp) = self.experiments.get(idx).cloned() {
            if let Some(steps) = exp.tutor_steps {
                self.active_chip = exp.chip;
                self.tutor.start(exp.title, exp.chip, steps);
                match exp.chip {
                    ChipKind::Mda8051 => {
                        self.tutor.on_8051_kit_mode(self.kit51.mode == KitMode::Kit);
                    }
                    ChipKind::Mda8086 => {
                        self.tutor.on_8086_kit_mode(self.kit86.mode == KitMode::Kit);
                    }
                }
                self.status_msg = format!("Guided Keypad Tutor started for {}.", exp.number);
            }
        }
    }

    fn open_asm_dialog(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Assembly Source", &["asm", "a51", "inc", "txt"])
            .pick_file()
        {
            if let Ok(txt) = std::fs::read_to_string(&path) {
                match self.active_chip {
                    ChipKind::Mda8086 => {
                        self.code_8086 = txt;
                        self.diag_8086.clear();
                    }
                    ChipKind::Mda8051 => {
                        self.code_8051 = txt;
                        self.diag_8051.clear();
                    }
                }
                self.status_msg = format!("Opened {}", path.display());
            }
        }
    }

    fn save_asm_dialog(&mut self) {
        let default_name = match self.active_chip {
            ChipKind::Mda8086 => "experiment_8086.asm",
            ChipKind::Mda8051 => "experiment_8051.asm",
        };
        if let Some(path) = rfd::FileDialog::new()
            .set_file_name(default_name)
            .add_filter("Assembly Source", &["asm"])
            .save_file()
        {
            let content = match self.active_chip {
                ChipKind::Mda8086 => &self.code_8086,
                ChipKind::Mda8051 => &self.code_8051,
            };
            if std::fs::write(&path, content).is_ok() {
                self.status_msg = format!("Saved {}", path.display());
            }
        }
    }

    fn export_hex_dialog(&mut self) {
        self.assemble_active();
        let hex_opt = match self.active_chip {
            ChipKind::Mda8086 => self.kit86.last_asm.as_ref().map(|a| a.intel_hex.clone()),
            ChipKind::Mda8051 => self.kit51.last_asm.as_ref().map(|a| a.intel_hex.clone()),
        };
        if let Some(hex) = hex_opt {
            if let Some(path) = rfd::FileDialog::new()
                .set_file_name("program.hex")
                .add_filter("Intel HEX", &["hex"])
                .save_file()
            {
                if std::fs::write(&path, hex).is_ok() {
                    self.status_msg = format!("Exported Intel HEX to {}", path.display());
                }
            }
        }
    }

    fn import_pdf_dialog(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("PDF Lab Manuals", &["pdf"])
            .pick_file()
        {
            if let Ok(bytes) = std::fs::read(&path) {
                let fname = path
                    .file_name()
                    .and_then(|s| s.to_str())
                    .unwrap_or("Imported.pdf")
                    .to_string();
                let id = format!("imported_{}", path.display());
                if let Some(existing) = self.pdf_docs.iter().position(|d| d.id == id) {
                    self.pdf_state.selected_doc_idx = existing;
                } else {
                    self.pdf_docs.push(PdfDocumentEntry {
                        id,
                        title: format!("[Imported] {}", fname),
                        chip: None,
                        bytes: Arc::new(bytes),
                        source_path: Some(path.clone()),
                        is_bundled: false,
                    });
                    self.pdf_state.selected_doc_idx = self.pdf_docs.len() - 1;
                }
                self.pdf_state.page_idx = 0;
                self.docs_tab = DocsTab::PdfViewer;
                self.docs_window_open = true;
                self.status_msg = format!("Opened PDF: {}", fname);
            }
        }
    }
}

impl MicoSimApp {
    fn docs_viewport_id() -> egui::ViewportId {
        egui::ViewportId::from_hash_of("micosim_docs_window")
    }

    pub fn open_docs_window(&mut self, ctx: &egui::Context, tab: DocsTab) {
        self.docs_tab = tab;
        let was_open = self.docs_window_open;
        self.docs_window_open = true;
        if was_open {
            let id = Self::docs_viewport_id();
            ctx.send_viewport_cmd_to(id, egui::ViewportCommand::Minimized(false));
            ctx.send_viewport_cmd_to(id, egui::ViewportCommand::Focus);
        }
    }

    fn arm_exit_watchdog(&mut self) {
        if !self.exiting {
            self.exiting = true;
            // Safeguard against Windows OpenGL/glutin/overlay teardown deadlocks:
            // normal eframe shutdown finishes in <50ms, so this only fires if the OS/GPU
            // driver hangs after the window is already hidden.
            std::thread::spawn(|| {
                std::thread::sleep(Duration::from_millis(1200));
                std::process::exit(0);
            });
        }
    }

    fn quit_app(&mut self, ctx: &egui::Context) {
        let had_docs = self.docs_window_open;
        self.docs_window_open = false;
        self.audio.shutdown();
        self.pdf_engine.shutdown();
        if had_docs {
            ctx.send_viewport_cmd_to(Self::docs_viewport_id(), egui::ViewportCommand::Visible(false));
            ctx.send_viewport_cmd_to(Self::docs_viewport_id(), egui::ViewportCommand::Close);
        }
        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        self.arm_exit_watchdog();
    }

    /// Run one frame of simulation & UI layout (also usable in headless tests).
    pub fn render_frame(&mut self, ctx: &egui::Context) {
        // Ensure closing the main window immediately hides it (preventing any black-screen
        // freeze frame), shuts down audio/PDF worker threads, and closes any secondary Docs
        // viewport cleanly.
        if self.exiting || ctx.input(|i| i.viewport().close_requested()) {
            let had_docs = self.docs_window_open;
            self.docs_window_open = false;
            self.audio.shutdown();
            self.pdf_engine.shutdown();
            if had_docs {
                ctx.send_viewport_cmd_to(
                    Self::docs_viewport_id(),
                    egui::ViewportCommand::Visible(false),
                );
                ctx.send_viewport_cmd_to(Self::docs_viewport_id(), egui::ViewportCommand::Close);
            }
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
            self.arm_exit_watchdog();
            // Still paint the Win98 background so the final swapchain frame is never solid black.
            egui::CentralPanel::default()
                .frame(egui::Frame::new().fill(BG_WIN98))
                .show(ctx, |_ui| {});
            return;
        }

        let now = Instant::now();
        let real_dt = (now - self.last_tick).as_secs_f32().min(0.05);
        self.last_tick = now;

        let active_running = match self.active_chip {
            ChipKind::Mda8086 => self.kit86.run_state.is_running(),
            ChipKind::Mda8051 => self.kit51.run_state.is_running(),
        };
        if active_running {
            self.snapshot_regs();
        }
        self.kit51.tick(real_dt * self.sim_speed);
        self.kit86.tick(real_dt * self.sim_speed);

        let spk_hz = match self.active_chip {
            ChipKind::Mda8086 => self.kit86.speaker.estimated_hz,
            ChipKind::Mda8051 => self.kit51.speaker.estimated_hz,
        };
        self.audio.update(spk_hz, self.audio_muted);

        let is_minimized = ctx.input(|i| i.viewport().minimized == Some(true))
            || ctx.screen_rect().width() < 20.0
            || ctx.screen_rect().height() < 20.0;

        if !is_minimized
            && (self.kit51.run_state.is_running()
                || self.kit86.run_state.is_running()
                || self.kit51.dc_motor.rpm > 1.0
                || self.kit51.dot_matrix.any_lit()
                || self.kit86.dot_matrix.any_lit()
                || self.tutor.active)
        {
            ctx.request_repaint_after(Duration::from_millis(16));
        }

        // Guard layout state when the main window is minimized (0x0 client area on Windows)
        // so restoring never sees clamped/corrupted column widths or heights.
        if is_minimized {
            if self.docs_window_open {
                self.render_docs_window(ctx);
            }
            return;
        }

        // ================= TOP MIDAS HEADER + MENU + TOOLBAR =================
        egui::TopBottomPanel::top("top_chrome")
            .frame(
                egui::Frame::new()
                    .fill(BG_WIN98)
                    .inner_margin(Margin::symmetric(6, 4)),
            )
            .show(ctx, |ui| {
            // Classic MIDAS Navy Title Strip
            let bar_rect = ui.allocate_space(Vec2::new(ui.available_width(), 24.0)).1;
            let p = ui.painter().with_clip_rect(bar_rect);
            p.rect_filled(bar_rect, 0.0, MIDAS_NAVY);
            p.text(
                bar_rect.left_center() + Vec2::new(8.0, 0.0),
                egui::Align2::LEFT_CENTER,
                "MicoSIM5186 — Official MIDAS MDA-8086 & MDA-8051 Simulator  [AAUB Lab Edition]",
                egui::FontId::proportional(12.5),
                Color32::WHITE,
            );
            if bar_rect.width() > 740.0 {
                p.text(
                    bar_rect.right_center() - Vec2::new(8.0, 0.0),
                    egui::Align2::RIGHT_CENTER,
                    "MIDAS ENGINEERING Co., LTD.",
                    egui::FontId::monospace(10.5),
                    Color32::from_rgb(0xC8, 0xDC, 0xFF),
                );
            }

            // Classic Menu Bar
            egui::menu::bar(ui, |ui| {
                ui.menu_button("File", |ui| {
                    if ui.button("New Blank Program").clicked() {
                        match self.active_chip {
                            ChipKind::Mda8086 => self.code_8086 = "CODE SEGMENT\nORG 1000H\n    NOP\n    HLT\nCODE ENDS\nEND\n".into(),
                            ChipKind::Mda8051 => self.code_8051 = "        ORG 0000H\n        JMP START\n        ORG 0030H\nSTART:  NOP\n        JMP START\n        END\n".into(),
                        }
                        ui.close_menu();
                    }
                    if ui.button("Open .ASM...").clicked() {
                        self.open_asm_dialog();
                        ui.close_menu();
                    }
                    if ui.button("Save .ASM...").clicked() {
                        self.save_asm_dialog();
                        ui.close_menu();
                    }
                    if ui.button("Export Intel .HEX...").clicked() {
                        self.export_hex_dialog();
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button("Import Lab Manual .PDF...").clicked() {
                        self.import_pdf_dialog();
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button("Exit").clicked() {
                        ui.close_menu();
                        self.quit_app(ctx);
                    }
                });

                ui.menu_button("Chip", |ui| {
                    if ui.radio_value(&mut self.active_chip, ChipKind::Mda8086, "MDA-8086 Microprocessor").clicked() {
                        ui.close_menu();
                    }
                    if ui.radio_value(&mut self.active_chip, ChipKind::Mda8051, "MDA-8051 Microcontroller").clicked() {
                        ui.close_menu();
                    }
                });

                ui.menu_button("Execute", |ui| {
                    if ui.button("Assemble & Load (AL)").clicked() {
                        self.assemble_active();
                        ui.close_menu();
                    }
                    if ui.button("Run (G)").clicked() {
                        self.run_active();
                        ui.close_menu();
                    }
                    if ui.button("Pause").clicked() {
                        self.pause_active();
                        ui.close_menu();
                    }
                    if ui.button("Single Step (STP / T)").clicked() {
                        self.step_active();
                        ui.close_menu();
                    }
                    if ui.button("Hardware Reset (RES)").clicked() {
                        self.reset_active();
                        ui.close_menu();
                    }
                });

                ui.menu_button("Experiments", |ui| {
                    ui.label(egui::RichText::new("MDA-8051 Section").strong());
                    for i in 0..self.experiments.len() {
                        if self.experiments[i].chip == ChipKind::Mda8051 {
                            let lbl = format!("{} — {}", self.experiments[i].number, self.experiments[i].title);
                            if ui.button(lbl).clicked() {
                                self.select_and_load_experiment(i, true);
                                ui.close_menu();
                            }
                        }
                    }
                    ui.separator();
                    ui.label(egui::RichText::new("MDA-8086 Section").strong());
                    for i in 0..self.experiments.len() {
                        if self.experiments[i].chip == ChipKind::Mda8086 {
                            let lbl = format!("{} — {}", self.experiments[i].number, self.experiments[i].title);
                            if ui.button(lbl).clicked() {
                                self.select_and_load_experiment(i, true);
                                ui.close_menu();
                            }
                        }
                    }
                });

                ui.menu_button("Window", |ui| {
                    if ui.button("Open Lab Guide Window").clicked() {
                        self.open_docs_window(ctx, DocsTab::LabGuide);
                        ui.close_menu();
                    }
                    if ui.button("Open PDF Viewer Window").clicked() {
                        self.open_docs_window(ctx, DocsTab::PdfViewer);
                        ui.close_menu();
                    }
                    if ui.button("Open Homework Window").clicked() {
                        self.open_docs_window(ctx, DocsTab::Homework);
                        ui.close_menu();
                    }
                    ui.separator();
                    let is_max = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
                    if ui
                        .button(if is_max { "Restore Window" } else { "Maximize Window" })
                        .clicked()
                    {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!is_max));
                        ui.close_menu();
                    }
                    if ui.button("Minimize Window").clicked() {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
                        ui.close_menu();
                    }
                });

                ui.menu_button("Help", |ui| {
                    if ui.button("About MicoSIM5186").clicked() {
                        self.show_about_modal = true;
                        ui.close_menu();
                    }
                });
            });

            ui.separator();

            // Dedicated Prominent Chip Workspace Switcher Strip
            egui::Frame::new()
                .fill(Color32::from_rgb(0xC2, 0xBE, 0xB5))
                .stroke(Stroke::new(1.0_f32, BEVEL_DARK))
                .inner_margin(Margin::symmetric(8, 4))
                .show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.vertical(|ui| {
                            ui.add_space(4.0);
                            ui.label(
                                egui::RichText::new("CHIP WORKSPACE:")
                                    .strong()
                                    .color(MIDAS_NAVY)
                                    .size(11.0),
                            );
                            ui.label(
                                egui::RichText::new("Click to switch board")
                                    .color(TEXT_MUTED)
                                    .size(9.5),
                            );
                        });
                        ui.add_space(4.0);

                        if retro_chip_tab(
                            ui,
                            "MDA-8086 MICROPROCESSOR",
                            "16-bit CPU | Dual 8255A | 7-Seg FND1",
                            self.active_chip == ChipKind::Mda8086,
                        )
                        .clicked()
                        {
                            self.active_chip = ChipKind::Mda8086;
                        }

                        if retro_chip_tab(
                            ui,
                            "MDA-8051 MICROCONTROLLER",
                            "8-bit MCU | 16x2 LCD | DAC DC Motor",
                            self.active_chip == ChipKind::Mda8051,
                        )
                        .clicked()
                        {
                            self.active_chip = ChipKind::Mda8051;
                        }

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let active_lbl = match self.active_chip {
                                ChipKind::Mda8086 => "ACTIVE KIT: MDA-8086",
                                ChipKind::Mda8051 => "ACTIVE KIT: MDA-8051",
                            };
                            egui::Frame::new()
                                .fill(PCB_GREEN)
                                .stroke(Stroke::new(1.5_f32, PCB_DARK))
                                .inner_margin(Margin::symmetric(10, 5))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        let (lr, _) = ui.allocate_exact_size(Vec2::splat(10.0), egui::Sense::hover());
                                        draw_led_circle(ui.painter(), lr.center(), 4.2, true, LED_GREEN_ON);
                                        ui.label(
                                            egui::RichText::new(active_lbl)
                                                .color(Color32::WHITE)
                                                .strong()
                                                .monospace()
                                                .size(11.0),
                                        );
                                    });
                                });
                        });
                    });
                });

            ui.add_space(3.0);

            // File & Hardware Utility Toolbar
            ui.horizontal_wrapped(|ui| {

                if retro_icon_button(ui, RetroIcon::Open, "Open .ASM", false).clicked() {
                    self.open_asm_dialog();
                }
                if retro_icon_button(ui, RetroIcon::Save, "Save .ASM", false).clicked() {
                    self.save_asm_dialog();
                }
                if retro_icon_button(ui, RetroIcon::Export, "Export .HEX", false).clicked() {
                    self.export_hex_dialog();
                }

                ui.separator();
                let cur_exp_idx = self.active_exp_index();
                if retro_icon_button(ui, RetroIcon::AutoWire, "Auto-Wire", false)
                    .on_hover_text("Set jumpers, ribbon cables & +12V switches for the active experiment")
                    .clicked()
                {
                    self.apply_auto_wire(cur_exp_idx);
                }
                if self.experiments.get(cur_exp_idx).and_then(|e| e.tutor_steps.as_ref()).is_some()
                    && retro_icon_button(ui, RetroIcon::Tutor, "Keypad Tutor", self.tutor.active).clicked()
                {
                    if self.tutor.active {
                        self.tutor.stop();
                    } else {
                        self.start_tutor_for_exp(cur_exp_idx);
                    }
                }

                ui.separator();
                if retro_icon_button(
                    ui,
                    RetroIcon::Book,
                    "Lab Guide",
                    self.docs_window_open && self.docs_tab == DocsTab::LabGuide,
                )
                .on_hover_text("Open Lab Guide in a separate resizable window")
                .clicked()
                {
                    self.open_docs_window(ctx, DocsTab::LabGuide);
                }
                if retro_icon_button(
                    ui,
                    RetroIcon::Pdf,
                    "PDF Viewer",
                    self.docs_window_open && self.docs_tab == DocsTab::PdfViewer,
                )
                .on_hover_text("Open Official PDF Lab Manuals in a separate window")
                .clicked()
                {
                    self.open_docs_window(ctx, DocsTab::PdfViewer);
                }
                if retro_icon_button(
                    ui,
                    RetroIcon::Homework,
                    "Homework",
                    self.docs_window_open && self.docs_tab == DocsTab::Homework,
                )
                .on_hover_text("Open Homework Auto-Verifier in a separate window")
                .clicked()
                {
                    self.open_docs_window(ctx, DocsTab::Homework);
                }

                ui.separator();
                ui.label("Speed:");
                ui.add(egui::Slider::new(&mut self.sim_speed, 0.2..=8.0).suffix("x").logarithmic(true));
                let (audio_icon, audio_lbl) = if self.audio_muted {
                    (RetroIcon::SpeakerOff, "Muted")
                } else {
                    (RetroIcon::SpeakerOn, "Speaker")
                };
                if retro_icon_button(ui, audio_icon, audio_lbl, !self.audio_muted).clicked() {
                    self.audio_muted = !self.audio_muted;
                }
            });
        });

        // ================= BOTTOM CLASSIC WIN98 STATUS BAR =================
        egui::TopBottomPanel::bottom("status_bar")
            .frame(
                egui::Frame::new()
                    .fill(BG_WIN98)
                    .stroke(Stroke::new(1.0_f32, BEVEL_DARK))
                    .inner_margin(Margin::symmetric(6, 3)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let (mode_lbl, state_lbl, pc_lbl, cyc_lbl, clk_lbl) = match self.active_chip {
                        ChipKind::Mda8086 => (
                            self.kit86.mode.label(),
                            self.kit86.run_state.label(),
                            format!("CS:IP={:04X}:{:04X}", self.kit86.cpu.cs, self.kit86.cpu.ip),
                            format!("Cycles: {}", self.kit86.cpu.cycles),
                            format!("{:.2} MHz", CLOCK_HZ_8086 / 1e6),
                        ),
                        ChipKind::Mda8051 => (
                            self.kit51.mode.label(),
                            self.kit51.run_state.label(),
                            format!("PC={:04X}H", self.kit51.cpu.pc),
                            format!("Cycles: {}", self.kit51.cpu.cycles),
                            format!("{:.4} MHz", CLOCK_HZ_8051 / 1e6),
                        ),
                    };

                    status_cell(ui, self.active_chip.short_name());
                    status_cell(ui, mode_lbl);
                    status_cell(ui, &state_lbl);
                    status_cell(ui, &pc_lbl);
                    status_cell(ui, &clk_lbl);
                    status_cell(ui, &cyc_lbl);
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(&self.status_msg)
                                .size(11.0)
                                .color(TEXT_DARK),
                        )
                        .truncate(),
                    )
                    .on_hover_text(&self.status_msg);
                });
            });

        // ================= MAIN SCROLLABLE DOCUMENT WORKSPACE =================
        // The entire workspace scrolls vertically as one cohesive document so that opening
        // the bottom section (Lab Guide / PDF Viewer / Registers / Memory / 8255A PPI / Homework)
        // creates a spacious new area BELOW the Hardware Board & Code Editor without squishing them.
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(BG_WIN98)
                    .inner_margin(Margin::symmetric(6, 4)),
            )
            .show(ctx, |ui| {
                let viewport_h = ui.available_height();

                let scroll_out = egui::ScrollArea::vertical()
                    .id_salt("main_workspace_scroll")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        // Reserve a clean right gutter for the solid vertical scrollbar so
                        // right-aligned buttons (Copy, Send, Open Below v) never clip.
                        let scrollbar_gutter = 18.0_f32;
                        let content_w = (ui.available_width() - scrollbar_gutter).max(780.0);
                        ui.set_max_width(content_w);

                        // Top anchor for quick "Top ^" jump from the bottom section
                        let top_anchor = ui.allocate_space(Vec2::new(content_w, 0.0)).1;
                        if self.scroll_to_top_frames > 0 {
                            ui.scroll_to_rect(top_anchor, Some(egui::Align::TOP));
                            self.scroll_to_top_frames -= 1;
                            ctx.request_repaint();
                        }

                        // ================= SECTION 1: UPPER WORKSPACE (PCB BOARD | SPLITTER | EDITOR + TERMINAL) =================
                        let splitter_w = 8.0_f32;
                        let h_gaps = 2.0 * ui.spacing().item_spacing.x;
                        let min_left_w = 440.0_f32;
                        let min_right_w = 340.0_f32;
                        let max_right_w =
                            (content_w - min_left_w - splitter_w - h_gaps).max(min_right_w);
                        self.right_panel_width =
                            self.right_panel_width.clamp(min_right_w, max_right_w);
                        let left_w =
                            (content_w - self.right_panel_width - splitter_w - h_gaps).max(320.0);

                        let cached_board_h = match self.active_chip {
                            ChipKind::Mda8051 => self.last_board_height_8051,
                            ChipKind::Mda8086 => self.last_board_height_8086,
                        };
                        // Upper workspace keeps its full comfortable height even when the bottom
                        // section is open; when closed, the bottom tab bar sits neatly at the bottom
                        // of the viewport.
                        let target_upper_h = cached_board_h
                            .max(viewport_h - 46.0)
                            .max(580.0);

                        ui.horizontal_top(|ui| {
                            // ---------- LEFT COLUMN: GUIDED TUTOR + INTERACTIVE HARDWARE BOARD ----------
                            let left_resp = ui.allocate_ui_with_layout(
                                Vec2::new(left_w, 0.0),
                                egui::Layout::top_down(egui::Align::Min),
                                |ui| {
                                    ui.set_min_width(left_w);
                                    ui.set_max_width(left_w);

                                    // Guided Keypad Tutor strip when active
                                    if self.tutor.active && self.tutor.chip == self.active_chip {
                                        egui::Frame::new()
                                            .fill(Color32::from_rgb(0xFF, 0xF8, 0xD6))
                                            .stroke(Stroke::new(2.0_f32, TUTOR_AMBER))
                                            .inner_margin(Margin::same(8))
                                            .show(ui, |ui| {
                                                ui.horizontal(|ui| {
                                                    ui.label(
                                                        egui::RichText::new(format!(
                                                            "[TUTOR] Guided Keypad Tutor - {}",
                                                            self.tutor.title
                                                        ))
                                                        .strong()
                                                        .color(MIDAS_NAVY)
                                                        .size(12.0),
                                                    );
                                                    ui.with_layout(
                                                        egui::Layout::right_to_left(egui::Align::Center),
                                                        |ui| {
                                                            if retro_button(ui, "Close Tutor", false).clicked() {
                                                                self.tutor.stop();
                                                            }
                                                        },
                                                    );
                                                });
                                                if self.tutor.completed {
                                                    ui.colored_label(
                                                        Color32::from_rgb(0x0D, 0x6E, 0x25),
                                                        egui::RichText::new(
                                                            "[DONE] Walkthrough Complete! Check the hardware indicators & LCD/LED display.",
                                                        )
                                                        .strong(),
                                                    );
                                                } else if let Some(step) = self.tutor.current_step() {
                                                    ui.label(
                                                        egui::RichText::new(format!(
                                                            "Step {}/{}: {}",
                                                            self.tutor.current_idx + 1,
                                                            self.tutor.steps.len(),
                                                            step.instruction
                                                        ))
                                                        .strong()
                                                        .size(12.0),
                                                    );
                                                    ui.label(
                                                        egui::RichText::new(format!(
                                                            "Expected Display: {}",
                                                            step.expected_display
                                                        ))
                                                        .monospace()
                                                        .color(TEXT_MUTED)
                                                        .size(11.0),
                                                    );
                                                }
                                            });
                                        ui.add_space(6.0);
                                    }

                                    // Horizontal-only ScrollArea so the PCB board renders at its full
                                    // natural vertical height with zero inner vertical clipping.
                                    egui::ScrollArea::horizontal()
                                        .id_salt(("board_hscroll", self.active_chip))
                                        .auto_shrink([false, true])
                                        .show(ui, |ui| {
                                            let mut auto_wire_clicked = false;
                                            let exp_idx = self.active_exp_index();
                                            let exp_id = self
                                                .experiments
                                                .get(exp_idx)
                                                .map(|e| e.id)
                                                .unwrap_or("");
                                            match self.active_chip {
                                                ChipKind::Mda8086 => {
                                                    draw_board_8086(
                                                        ui,
                                                        &mut self.kit86,
                                                        &mut self.tutor,
                                                        exp_id,
                                                        &mut auto_wire_clicked,
                                                    );
                                                }
                                                ChipKind::Mda8051 => {
                                                    draw_board_8051(
                                                        ui,
                                                        &mut self.kit51,
                                                        &mut self.tutor,
                                                        exp_id,
                                                        &mut auto_wire_clicked,
                                                    );
                                                }
                                            }
                                            if auto_wire_clicked {
                                                self.apply_auto_wire(exp_idx);
                                            }
                                        });
                                },
                            );

                            let measured_h = left_resp.response.rect.height();
                            if measured_h > 200.0 {
                                let clamped_h = measured_h.clamp(520.0, 1400.0);
                                match self.active_chip {
                                    ChipKind::Mda8051 => self.last_board_height_8051 = clamped_h,
                                    ChipKind::Mda8086 => self.last_board_height_8086 = clamped_h,
                                }
                            }

                            // ---------- DRAGGABLE VERTICAL SPLITTER (PCB | IDE) ----------
                            let dx = retro_v_splitter(ui, "main_v_splitter", splitter_w, target_upper_h);
                            if dx.abs() > 0.0 {
                                self.right_panel_width =
                                    (self.right_panel_width - dx).clamp(min_right_w, max_right_w);
                            }

                            // ---------- RIGHT COLUMN: EXEC TOOLBAR + CODE EDITOR + TERMINAL ----------
                            ui.allocate_ui_with_layout(
                                Vec2::new(self.right_panel_width, target_upper_h),
                                egui::Layout::top_down(egui::Align::Min),
                                |ui| {
                                    ui.set_min_width(self.right_panel_width);
                                    ui.set_max_width(self.right_panel_width);

                                    ui.horizontal_wrapped(|ui| {
                                        if retro_icon_button(ui, RetroIcon::Load, "AL (Load)", false)
                                            .on_hover_text("Assemble source code & load to kit RAM")
                                            .clicked()
                                        {
                                            self.assemble_active();
                                        }
                                        let is_run = match self.active_chip {
                                            ChipKind::Mda8086 => self.kit86.run_state.is_running(),
                                            ChipKind::Mda8051 => self.kit51.run_state.is_running(),
                                        };
                                        if retro_icon_button(ui, RetroIcon::Run, "Run", is_run).clicked() {
                                            self.run_active();
                                        }
                                        if retro_icon_button(ui, RetroIcon::Pause, "Pause", false).clicked() {
                                            self.pause_active();
                                        }
                                        if retro_icon_button(ui, RetroIcon::Step, "Step", false).clicked() {
                                            self.step_active();
                                        }
                                        if retro_icon_button(ui, RetroIcon::Reset, "Reset", false).clicked() {
                                            self.reset_active();
                                        }
                                    });
                                    ui.add_space(4.0);

                                    let rem_h = ui.available_height().max(340.0);
                                    let hsplit_h = 8.0_f32;
                                    let usable_h = (rem_h - hsplit_h).max(300.0);
                                    let editor_h = (usable_h * self.editor_split_ratio)
                                        .clamp(180.0, (usable_h - 150.0).max(180.0));
                                    let term_h = (usable_h - editor_h).max(150.0);

                                    let cur_exp_idx = self.active_exp_index();
                                    let now_sec = ctx.input(|i| i.time);
                                    let copied_recently = now_sec < self.copy_feedback_until;
                                    if copied_recently {
                                        ctx.request_repaint_after(Duration::from_millis(200));
                                    }

                                    let mut editor_action = EditorAction::None;
                                    ui.allocate_ui_with_layout(
                                        Vec2::new(ui.available_width(), editor_h),
                                        egui::Layout::top_down(egui::Align::Min),
                                        |ui| match self.active_chip {
                                            ChipKind::Mda8086 => {
                                                let active_ln =
                                                    self.kit86.breakpoints.line_for_addr(self.kit86.cpu.ip);
                                                editor_action = draw_code_editor(
                                                    ui,
                                                    ChipKind::Mda8086,
                                                    &mut self.code_8086,
                                                    &mut self.kit86.breakpoints,
                                                    active_ln,
                                                    &self.diag_8086,
                                                    &self.experiments,
                                                    cur_exp_idx,
                                                    copied_recently,
                                                );
                                            }
                                            ChipKind::Mda8051 => {
                                                let active_ln =
                                                    self.kit51.breakpoints.line_for_addr(self.kit51.cpu.pc);
                                                editor_action = draw_code_editor(
                                                    ui,
                                                    ChipKind::Mda8051,
                                                    &mut self.code_8051,
                                                    &mut self.kit51.breakpoints,
                                                    active_ln,
                                                    &self.diag_8051,
                                                    &self.experiments,
                                                    cur_exp_idx,
                                                    copied_recently,
                                                );
                                            }
                                        },
                                    );

                                    match editor_action {
                                        EditorAction::None => {}
                                        EditorAction::LoadExperiment(idx) => {
                                            self.select_and_load_experiment(idx, true);
                                        }
                                        EditorAction::CopyCode => {
                                            let src = match self.active_chip {
                                                ChipKind::Mda8086 => self.code_8086.clone(),
                                                ChipKind::Mda8051 => self.code_8051.clone(),
                                            };
                                            let lines = src.lines().count();
                                            ctx.copy_text(src);
                                            self.copy_feedback_until = now_sec + 1.5;
                                            self.status_msg = format!(
                                                "Copied {} source code ({} lines) to clipboard.",
                                                self.active_chip.short_name(),
                                                lines
                                            );
                                        }
                                    }

                                    // Draggable horizontal splitter between Code Editor & Terminal
                                    let dy = retro_h_splitter(
                                        ui,
                                        "ide_h_splitter",
                                        ui.available_width(),
                                        hsplit_h,
                                    );
                                    if dy.abs() > 0.0 {
                                        self.editor_split_ratio =
                                            ((editor_h + dy) / usable_h).clamp(0.28, 0.78);
                                    }

                                    let mut submitted = None;
                                    ui.allocate_ui_with_layout(
                                        Vec2::new(ui.available_width(), term_h),
                                        egui::Layout::top_down(egui::Align::Min),
                                        |ui| match self.active_chip {
                                            ChipKind::Mda8086 => {
                                                draw_terminal(
                                                    ui,
                                                    ChipKind::Mda8086,
                                                    &self.kit86.terminal_lines,
                                                    &mut self.term_input_8086,
                                                    &mut submitted,
                                                );
                                            }
                                            ChipKind::Mda8051 => {
                                                draw_terminal(
                                                    ui,
                                                    ChipKind::Mda8051,
                                                    &self.kit51.terminal_lines,
                                                    &mut self.term_input_8051,
                                                    &mut submitted,
                                                );
                                            }
                                        },
                                    );
                                    if let Some(cmd) = submitted {
                                        match self.active_chip {
                                            ChipKind::Mda8086 => self.kit86.exec_terminal_cmd(&cmd),
                                            ChipKind::Mda8051 => self.kit51.exec_terminal_cmd(&cmd),
                                        }
                                    }
                                },
                            );
                        });

                        // ================= SECTION 2: HARDWARE INSPECTOR BELOW WORKSPACE =================
                        // Registers, Memory, and 8255A PPI expand naturally below the PCB & IDE
                        // without auto-scrolling away or hiding/blocking the upper workspace.
                        ui.add_space(8.0);

                        let tab_bar_resp = egui::Frame::new()
                            .fill(Color32::from_rgb(0xC2, 0xBE, 0xB5))
                            .stroke(Stroke::new(1.0_f32, BEVEL_DARK))
                            .inner_margin(Margin::symmetric(8, 5))
                            .show(ui, |ui| {
                                let tab_inner_w = (content_w - 18.0).max(200.0);
                                ui.set_min_width(tab_inner_w);
                                ui.set_max_width(tab_inner_w);
                                ui.horizontal(|ui| {
                                    ui.horizontal_wrapped(|ui| {
                                        ui.label(
                                            egui::RichText::new("HARDWARE INSPECTOR:")
                                                .strong()
                                                .color(MIDAS_NAVY)
                                                .size(11.0),
                                        );
                                        for (tab, lbl) in [
                                            (InspectorTab::Registers, "Registers"),
                                            (InspectorTab::Memory, "Memory"),
                                            (InspectorTab::Ppi8255, "8255A PPI"),
                                        ] {
                                            let is_sel = self.bottom_panel_open
                                                && self.inspector_tab == tab;
                                            if retro_button(ui, lbl, is_sel).clicked() {
                                                self.inspector_tab = tab;
                                                self.bottom_panel_open = true;
                                            }
                                        }
                                    });

                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            let toggle_lbl = if self.bottom_panel_open {
                                                "Hide ^"
                                            } else {
                                                "Open Below v"
                                            };
                                            if retro_button(ui, toggle_lbl, false).clicked() {
                                                self.bottom_panel_open = !self.bottom_panel_open;
                                            }
                                            if self.bottom_panel_open
                                                && retro_button(ui, "Top ^", false)
                                                    .on_hover_text(
                                                        "Scroll back up to Hardware Board & Code Editor",
                                                    )
                                                    .clicked()
                                            {
                                                self.scroll_to_top_frames = 2;
                                            }
                                        },
                                    );
                                });
                            });
                        draw_bevel(ui.painter(), tab_bar_resp.response.rect, true);

                        if self.bottom_panel_open {
                            ui.add_space(6.0);
                            match self.inspector_tab {
                                InspectorTab::Registers => match self.active_chip {
                                    ChipKind::Mda8086 => {
                                        draw_registers_8086(ui, &self.kit86, &self.prev_regs_86);
                                    }
                                    ChipKind::Mda8051 => {
                                        draw_registers_8051(ui, &self.kit51, &self.prev_regs_51);
                                    }
                                },
                                InspectorTab::Memory => match self.active_chip {
                                    ChipKind::Mda8086 => draw_memory_8086(
                                        ui,
                                        &self.kit86,
                                        &mut self.mem_addr_input_86,
                                        &mut self.mem_base_86,
                                    ),
                                    ChipKind::Mda8051 => draw_memory_8051(
                                        ui,
                                        &self.kit51,
                                        &mut self.mem_region_51,
                                        &mut self.mem_addr_input_51,
                                        &mut self.mem_base_51,
                                    ),
                                },
                                InspectorTab::Ppi8255 => match self.active_chip {
                                    ChipKind::Mda8086 => draw_ppi_inspector(
                                        ui,
                                        &[&self.kit86.ppi_cs1, &self.kit86.ppi_cs2],
                                    ),
                                    ChipKind::Mda8051 => draw_ppi_inspector(
                                        ui,
                                        &[&self.kit51.ppi_lcd, &self.kit51.ppi_dot],
                                    ),
                                },
                            }
                            ui.add_space(16.0);
                        }
                    });
                let _ = scroll_out;
            });

        // ================= SEPARATE OS WINDOW: LAB GUIDE / PDF VIEWER / HOMEWORK =================
        if self.docs_window_open {
            self.render_docs_window(ctx);
        }

        if self.show_about_modal {
            egui::Window::new("About MicoSIM5186")
                .collapsible(false)
                .resizable(false)
                .show(ctx, |ui| {
                    ui.label(egui::RichText::new("MicoSIM5186 v1.0.0").strong().size(14.0));
                    ui.label("Portable Windows Simulator for MIDAS MDA-8086 & MDA-8051 (MDA-WinEMS51 VER 6.1)");
                    ui.label("Includes pure-Rust 8086 & 8051 Assemblers, Hardware Kit Boards, Closed-Loop Motor Physics, Guided Keypad Tutor, Native Windows PDF Viewer, and Homework Auto-Verifier.");
                    ui.add_space(6.0);
                    if retro_button(ui, "OK", true).clicked() {
                        self.show_about_modal = false;
                    }
                });
        }
    }

    fn render_docs_window(&mut self, ctx: &egui::Context) {
        let vp_id = Self::docs_viewport_id();
        let mut vp_builder = egui::ViewportBuilder::default()
            .with_title("MicoSIM5186 — Lab Guide, PDF Manuals & Homework")
            .with_inner_size([960.0, 720.0])
            .with_min_inner_size([620.0, 460.0])
            .with_decorations(true)
            .with_resizable(true)
            .with_minimize_button(true)
            .with_maximize_button(true)
            .with_close_button(true);

        if let Ok(icon) = eframe::icon_data::from_png_bytes(include_bytes!("../assets/logo.png")) {
            vp_builder = vp_builder.with_icon(Arc::new(icon));
        }

        ctx.show_viewport_immediate(vp_id, vp_builder, |vp_ctx, class| {
            // Closing the Docs window hides it without quitting the main simulator.
            if vp_ctx.input(|i| i.viewport().close_requested()) {
                self.docs_window_open = false;
                return;
            }

            if class == egui::ViewportClass::Embedded {
                let mut open = self.docs_window_open;
                egui::Window::new("MicoSIM5186 — Lab Guide, PDF Manuals & Homework")
                    .id(egui::Id::new("micosim_docs_embedded_win"))
                    .open(&mut open)
                    .default_pos(egui::pos2(80.0, 60.0))
                    .default_size(Vec2::new(960.0, 680.0))
                    .resizable(true)
                    .collapsible(false)
                    .show(vp_ctx, |ui| {
                        self.draw_docs_window_tabbar(ui, vp_ctx);
                        ui.add_space(4.0);
                        self.draw_docs_window_body(ui, vp_ctx);
                    });
                self.docs_window_open = open;
            } else {
                egui::TopBottomPanel::top("docs_win_tabs")
                    .frame(
                        egui::Frame::new()
                            .fill(Color32::from_rgb(0xC2, 0xBE, 0xB5))
                            .stroke(Stroke::new(1.0_f32, BEVEL_DARK))
                            .inner_margin(Margin::symmetric(8, 5)),
                    )
                    .show(vp_ctx, |ui| {
                        self.draw_docs_window_tabbar(ui, vp_ctx);
                    });

                egui::CentralPanel::default()
                    .frame(
                        egui::Frame::new()
                            .fill(BG_WIN98)
                            .inner_margin(Margin::same(6)),
                    )
                    .show(vp_ctx, |ui| {
                        self.draw_docs_window_body(ui, vp_ctx);
                    });
            }
        });
    }

    fn draw_docs_window_tabbar(&mut self, ui: &mut egui::Ui, vp_ctx: &egui::Context) {
        ui.horizontal(|ui| {
            ui.horizontal_wrapped(|ui| {
                if retro_icon_button(ui, RetroIcon::Book, "Lab Guide", self.docs_tab == DocsTab::LabGuide)
                    .clicked()
                {
                    self.docs_tab = DocsTab::LabGuide;
                }
                if retro_icon_button(ui, RetroIcon::Pdf, "PDF Viewer", self.docs_tab == DocsTab::PdfViewer)
                    .clicked()
                {
                    self.docs_tab = DocsTab::PdfViewer;
                }
                if retro_icon_button(
                    ui,
                    RetroIcon::Homework,
                    "Homework",
                    self.docs_tab == DocsTab::Homework,
                )
                .clicked()
                {
                    self.docs_tab = DocsTab::Homework;
                }
            });

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if retro_button(ui, "Close", false).clicked() {
                    self.docs_window_open = false;
                    vp_ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
                ui.label(
                    egui::RichText::new(format!("Active Kit: {}", self.active_chip.short_name()))
                        .monospace()
                        .strong()
                        .color(MIDAS_NAVY)
                        .size(11.0),
                );
            });
        });
    }

    fn draw_docs_window_body(&mut self, ui: &mut egui::Ui, vp_ctx: &egui::Context) {
        match self.docs_tab {
            DocsTab::LabGuide => {
                let exp_idx = self.active_exp_index();
                let act = draw_lab_guide_panel(ui, self.active_chip, &self.experiments, exp_idx);
                match act {
                    GuideAction::None => {}
                    GuideAction::SelectExperiment(i) => {
                        self.select_and_load_experiment(i, false);
                    }
                    GuideAction::LoadTemplateAndWire(i) => {
                        self.select_and_load_experiment(i, true);
                    }
                    GuideAction::AutoWireOnly(i) => {
                        self.apply_auto_wire(i);
                    }
                    GuideAction::StartTutor(i) => {
                        self.start_tutor_for_exp(i);
                        vp_ctx.send_viewport_cmd_to(
                            egui::ViewportId::ROOT,
                            egui::ViewportCommand::Focus,
                        );
                    }
                    GuideAction::OpenBundledPdfForExperiment(doc_id) => {
                        if let Some(p) = self.pdf_docs.iter().position(|d| d.id == doc_id) {
                            self.pdf_state.selected_doc_idx = p;
                            self.pdf_state.page_idx = 0;
                            self.docs_tab = DocsTab::PdfViewer;
                        }
                    }
                }
            }
            DocsTab::PdfViewer => {
                let act = draw_pdf_viewer_panel(
                    ui,
                    vp_ctx,
                    &self.pdf_docs,
                    &mut self.pdf_state,
                    &mut self.pdf_engine,
                );
                match act {
                    PdfPanelAction::None => {}
                    PdfPanelAction::ImportPdf => self.import_pdf_dialog(),
                    PdfPanelAction::RefreshManualsFolder => {
                        self.pdf_docs = build_initial_pdf_library(&self.experiments);
                        self.pdf_state.selected_doc_idx = 0;
                        self.pdf_state.page_idx = 0;
                        self.status_msg = format!(
                            "Scanned manuals/: {} PDF(s) ready.",
                            self.pdf_docs.len()
                        );
                    }
                }
            }
            DocsTab::Homework => {
                let src = match self.active_chip {
                    ChipKind::Mda8086 => self.code_8086.clone(),
                    ChipKind::Mda8051 => self.code_8051.clone(),
                };
                draw_homework_panel(ui, self.active_chip, &src, &mut self.hw_results);
            }
        }
    }
}

impl eframe::App for MicoSimApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.render_frame(ctx);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.docs_window_open = false;
        self.audio.shutdown();
        self.pdf_engine.shutdown();
    }
}

fn status_cell(ui: &mut egui::Ui, text: &str) {
    let f = egui::Frame::new()
        .fill(BG_WIN98)
        .stroke(Stroke::new(1.0_f32, BEVEL_DARK))
        .inner_margin(Margin::symmetric(6, 1));
    f.show(ui, |ui| {
        ui.label(egui::RichText::new(text).monospace().size(10.5).color(TEXT_DARK));
    });
}
