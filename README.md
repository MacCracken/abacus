# Abacus

Desktop calculator and unit converter for AGNOS.

Abacus is the native GUI for the [abaco](https://github.com/MacCracken/abaco) math engine. It provides an egui-based desktop application with expression evaluation, unit conversion, function plotting, and natural language math.

| | |
|---|---|
| ![The calculator with a result, recent calculations and a plot](docs/calculator.png) | ![The unit converter in another theme](docs/converter.png) |

## Features

- **Calculator** — evaluate expressions with 40+ math functions, variables (`rate = 4.5`), percentages (`200 / 50%`, `15% of 230`), modulo and scientific notation, in up to 4096 bytes
- **Unit Converter** — 103 built-in units across 18 categories (length, mass, temperature, time, data size, speed, area, volume, energy, pressure, angle, frequency, force, power, fuel economy, density, luminosity, viscosity)
- **Natural Language Math** — ask questions like "what's 15% of 847?" or "convert 5 miles to km". This is a small parser inside abacus: nothing leaves the machine. Currency conversion is recognised but has no source of exchange rates yet
- **Function Plotter** — graph of any expression in `x` (e.g. `sin(x)`, `x^2 - 3`), with the calculator's variables. It begins with x from -10 to 10; drag it to move, zoom with Ctrl and the wheel, and it is computed anew for what is shown
- **Calculation History** — persistent history with click-to-reuse; results can be selected and copied
- **AGNOS Look** — the MUDRA and SHANTA themes of [rupa](https://github.com/MacCracken/rupa), the design system of the AGNOS desktop, each dark and light

## Dependencies

- **abaco** 1.1 — math engine (tokenizer, functions, number theory, unit registry). The last Rust release; abaco itself is a [Cyrius](https://github.com/MacCracken/cyrius) library since 2.0
- **eframe/egui** — immediate-mode GUI framework
- **egui_plot** — function plotting

## Building

Rust 1.100 or later; `rust-toolchain.toml` pins the version used for development.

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

Settings are read from `~/.abacus/config.json` at start-up. Every setting is optional, and abacus never writes the file:

```json
{
  "max_history": 200,
  "window_width": 800,
  "window_height": 560,
  "plotter_enabled": true,
  "theme": "mudra-dark"
}
```

- `max_history` goes up to 1000; 0 keeps no history and empties the file.
- The window is at least 520 x 380.
- `theme` is `mudra-dark`, `mudra-light`, `shanta-dark` or `shanta-light`.

A number out of its range becomes the nearest one in it. A setting of the wrong kind has its default value, and so have all of them if the file is not valid JSON; the log says so.

The history is kept in `~/.abacus/history.json`, readable by the user only. One that cannot be read is set aside as `history.json.broken` in the same directory, which abacus never deletes. Without a `HOME` directory nothing is saved.

## Architecture

Abacus is a single crate: a library with everything in it, so that tests and benchmarks can drive the application without a window, and a thin binary. The mathematics comes from the `abaco` crate; `engine.rs` and `units.rs` repair what its last Rust release gets wrong (see the [audit](docs/audit/2026-12-26-audit.md)).

```
src/
  main.rs        — entry point: logging, settings, window
  app.rs         — AbacusApp state, eframe::App impl, sidebar
  calculator.rs  — calculator panel (expression input + result display)
  converter.rs   — unit converter panel (category browser, combo boxes)
  history.rs     — calculation history: persistent list and its view
  plot.rs        — function plotter: sampling and panel
  engine.rs      — expression parser and number formatting on top of abaco
  units.rs       — unit lookup and conversion on top of abaco's registry
  nl.rs          — natural language input
  storage.rs     — private, atomic files under ~/.abacus
  config.rs      — AbacusConfig (settings)
  theme.rs       — rupa's themes, and the parts all views are made of
  error.rs       — AbacusError
tests/ui.rs      — the application driven by clicks and keys
tests/oracle.rs  — random expressions against two other evaluations
benches/         — criterion benchmarks
```

## Development

```bash
make check   # format, lints, tests
make all     # the same with cargo audit, cargo deny and the docs
make bench   # benchmarks
```

## Reference

- **abaco** — math engine: [github.com/MacCracken/abaco](https://github.com/MacCracken/abaco)
- **rupa** — the design system: [github.com/MacCracken/rupa](https://github.com/MacCracken/rupa)
- **nazar**, **tanur**, **jalwa** — other AGNOS desktop applications (system monitor, LLM studio, media player)

## License

AGPL-3.0-only
