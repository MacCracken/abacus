# Abacus

Desktop calculator and unit converter for AGNOS.

Abacus is the native GUI for the [abaco](https://github.com/MacCracken/abaco) math engine. It provides an egui-based desktop application with expression evaluation, unit conversion, inline function plotting, and AI-powered natural language math.

## Features

- **Calculator** — evaluate expressions with 40+ math functions, variables, scientific notation
- **Unit Converter** — 95+ built-in units across 14 categories (length, mass, temperature, volume, area, speed, time, pressure, energy, power, frequency, data, angle, force)
- **Natural Language Math** — ask questions like "what's 15% of 847?" or "convert 5 miles to km" (powered by abaco NL parser; advanced queries route through hoosh LLM gateway)
- **Function Plotter** — inline f(x) graph for any expression (e.g. `sin(x)`, `x^2 - 3`)
- **Calculation History** — persistent history with click-to-reuse
- **AGNOS Theme** — dark UI with teal accent, consistent with the AGNOS desktop

## Dependencies

- **abaco** — math engine (expression evaluation, unit conversion, NL parsing)
- **eframe/egui** — immediate-mode GUI framework
- **egui_plot** — function plotting

## Building

```bash
cargo build --release
# Binary: target/release/abacus
```

## Running

```bash
cargo run
# or
./target/release/abacus
```

## Configuration

Config is stored at `~/.abacus/config.json`. Settings include max history size, window dimensions, and optional hoosh endpoint for AI-powered NL math.

## Architecture

Abacus is a flat single-crate binary. All math logic lives in the `abaco` crate — this project is purely the desktop GUI layer.

```
src/
  main.rs        — entry point, eframe::run_native, tracing setup
  app.rs         — AbacusApp state, eframe::App impl, sidebar, plotter
  calculator.rs  — calculator panel (expression input + result display)
  converter.rs   — unit converter panel (category browser, combo boxes)
  history.rs     — calculation history list (grid, click-to-reuse)
  theme.rs       — AGNOS dark theme (teal accent)
  config.rs      — AbacusConfig (persistent settings)
  error.rs       — AbacusError
```

## Reference

- **abaco** — math engine: [github.com/MacCracken/abaco](https://github.com/MacCracken/abaco)
- **nazar**, **tanur**, **jalwa** — sibling AGNOS egui apps (system monitor, terminal, media player)

## License

GPL-3.0
