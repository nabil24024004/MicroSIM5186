# Contributing to MicoSIM5186

Welcome! **MicoSIM5186** is built for engineering students, instructors, and embedded systems learners working with the **MIDAS MDA-8051** and **MDA-8086** trainer kits. Contributions—especially new lab experiments, bug fixes, assembler improvements, and hardware peripheral enhancements—are warmly encouraged!

Please also review our [Code of Conduct](CODE_OF_CONDUCT.md) before participating.

---

## Quick Start

1. **Fork** [github.com/nabil24024004/MicoSIM5186](https://github.com/nabil24024004/MicoSIM5186) and clone your fork:
   ```bash
   git clone https://github.com/<your-github-username>/MicoSIM5186.git
   cd MicoSIM5186
   ```
2. **Create a feature branch** using a clear prefix:
   - `exp/<name>` — new MDA-8051 or MDA-8086 lab experiment (e.g. `exp/8051-timer0-pwm`)
   - `fix/<name>` — bug fix (e.g. `fix/8086-mul-flags`)
   - `feat/<name>` — new feature or peripheral improvement
   - `docs/<name>` — documentation or manual updates
   ```bash
   git checkout -b exp/my-lab-experiment
   ```
3. **Verify your local Rust toolchain** (Rust 1.75+ recommended on Windows 10/11 x64):
   ```powershell
   cargo check --all-targets
   cargo test
   cargo run
   ```

---

## Adding a New Lab Experiment

1. **Register the experiment** in `src/manuals/mod.rs` inside `all_experiments() -> Vec<Experiment>`:
   - Choose `ChipKind::Mda8051` or `ChipKind::Mda8086`.
   - Fill in `id`, `number`, `title`, `objectives`, `theory_sections`, `wiring_guide`, `procedure_steps`, `template_code`, and `homework_prompts`.
   - Set `auto_wire` to an appropriate `AutoWirePreset` variant (or `AutoWirePreset::None`).
2. **Optional — Add a Guided Keypad Walkthrough** in `src/manuals/tutor.rs`:
   - Return a `Vec<TutorStep>` using `TutorTarget::Ensure8051KitMode`, `TutorTarget::Press8051(...)`, `TutorTarget::Ensure8086KitMode`, or `TutorTarget::Press8086(...)`.
3. **Optional — Add an Automated Homework Check** in `src/manuals/homework.rs`:
   - Add a new `HomeworkId` variant, describe it in `HomeworkId::title()`, and add its simulation verification in `verify_homework()`.
4. **Add a simulation test** in `tests/sim_experiments.rs` confirming your template code assembles cleanly and produces the expected hardware state.

---

## Pull Request Checklist

Before opening a Pull Request, please confirm:

- [ ] `cargo check --all-targets` passes with **0 errors and 0 warnings**
- [ ] `cargo test` passes completely
- [ ] No compiled binaries or build artifacts (`target/`, `dist/`, `*.exe`, `*.msix`, `*.cer`, `*.pfx`) are committed
- [ ] Your PR title and description clearly explain what changed and why (and reference any related issue)

Thank you for helping make embedded systems labs more accessible for students!
