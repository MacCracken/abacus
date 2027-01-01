# Abacus

Desktop calculator and unit converter for AGNOS.

Abacus is the native GUI for the [abaco](https://github.com/MacCracken/abaco) math engine. It is a desktop application with expression evaluation, unit conversion, function plotting, and natural language math.

| | |
|---|---|
| ![The calculator with a result, recent calculations and a plot](docs/calculator.png) | ![The unit converter in another theme](docs/converter.png) |

## Features

- **Calculator** — evaluate expressions with 40+ math functions, variables (`rate = 4.5`), percentages (`200 / 50%`, `15% of 230`), modulo and scientific notation, in up to 4096 bytes
- **Unit Converter** — 103 built-in units across 18 categories (length, mass, temperature, time, data size, speed, area, volume, energy, pressure, angle, frequency, force, power, fuel economy, density, luminosity, viscosity)
- **Natural Language Math** — ask questions like "what's 15% of 847?" or "convert 5 miles to km". This is a small parser inside abacus: nothing leaves the machine. Currency conversion is recognised but has no source of exchange rates yet
- **Function Plotter** — graph of any expression in `x` (e.g. `sin(x)`, `x^2 - 3`), with the calculator's variables. It begins with x from -10 to 10; drag it to move, zoom with the wheel, bring it back with a double click, and it is computed anew for what is shown
- **Calculation History** — persistent history with click-to-reuse
- **Copy and Paste** — in every field, and for results: choose one with the pointer, or press Ctrl+C with nothing chosen to copy the answer. On AGNOS this needs aethersafha 0.18.6
- **AGNOS Look** — the MUDRA and SHANTA themes of [rupa](https://github.com/MacCracken/rupa), the design system of the AGNOS desktop, each dark and light

## Status

Abacus is written in [Cyrius](https://github.com/MacCracken/cyrius) 6.7.24 since 1.0.0. It opens its window on
[aethersafha](https://github.com/MacCracken/aethersafha), the desktop of AGNOS, and on any Wayland desktop. The last
version in Rust is 2026.12.26, kept in `rust-old/`.

Every result is the 64-bit float nearest to the exact one: `0.1 + 0.2 - 0.3` is 0, and so is `sin(pi)`
([the error limit](docs/adr/001-one-error-limit.md), [what changed](docs/development/port-conflicts.md)).

## Dependencies

- **[abaco](https://github.com/MacCracken/abaco)** 2.11.0 — exact numbers, functions, tokenizer
- **[dhancha](https://github.com/MacCracken/dhancha)** 0.14.0 — the widgets, with sadish, rupa, rekha, kashi and setu below it
- **[cylander](https://github.com/MacCracken/cylander)** 0.4.1 — the window, on both desktops, and with [takhti](https://github.com/MacCracken/takhti) 0.1.0 the clipboard
- the Cyrius standard library

It is one static binary. Its text is in Liberation Sans, which AGNOS has built in, and on Linux in that or DejaVu Sans, with
their fixed-width kin for numbers. Where neither is installed it takes the bitmap font it carries.

## Building

```bash
cyrius deps && cyrius build                       # build/abacus
cyrius build --agnos src/main.cyr build/abacus-agnos
bash scripts/gates.sh                             # every check, in about a minute
```

`build/shot` draws the window into a file, without a desktop: `cyrius build programs/shot.cyr build/shot`.

## Configuration

Settings are read from `~/.abacus/config.json` at start-up. Every setting is optional. Abacus writes the file only when you choose a theme
in its window, and changes nothing else in it:

```json
{
  "max_history": 200,
  "window_width": 800,
  "window_height": 560,
  "plotter_enabled": true,
  "theme": "system"
}
```

- `max_history` goes up to 1000; 0 keeps no history and empties the file.
- The window is at least 520 x 380.
- `theme` is `system`, `mudra-dark`, `mudra-light`, `shanta-dark` or `shanta-light`. `system` is the theme of the desktop, and changes with
  it. The AGNOS desktop says which one it shows; where a desktop does not, as on Wayland, `system` is `mudra-dark`. The box at the foot of
  the sidebar chooses among the same five.

A number out of its range becomes the nearest one in it. A setting of the wrong kind has its default value, and so have all of them if the file is not valid JSON; the log says so.

The history is kept in `~/.abacus/history.json`, readable by the user only. One that cannot be read is set aside as `history.json.broken` in the same directory, which abacus never deletes. Without a `HOME` directory nothing is saved.

## Architecture

```
src/
  main.cyr      — entry point
  lib.cyr       — everything else, in order
  engine.cyr    — expressions: our grammar over abaco's exact numbers
  units.cyr     — the 103 units, finding one by what is typed, conversion
  nl.cyr        — typed text: questions, conversions, assignments
  plot.cyr      — sampling of a graph, its range and its axes
  number.cyr    — the text of a number, both ways
  app.cyr       — the state of the application, without drawing
  history.cyr, config.cyr, storage.cyr — the files under ~/.abacus
  error.cyr, text.cyr — messages; words and blanks
programs/answers.cyr     — a line of text in, its answer and bits out
scripts/oracle/truth.py  — the truth: random texts with their exact values
tests/                   — the suites and benchmarks
rust-old/                — abacus 2026.12.26, the specification of what to port
```

## Development

```bash
bash scripts/gates.sh            # format, lint, tests, the oracle, the same bits on three targets
cyrius bench tests/abacus.bcyr   # benchmarks
```

The gates need Python 3 and libmpfr, and qemu-aarch64 and wine for the other targets.

## Reference

- **abaco** — math engine: [github.com/MacCracken/abaco](https://github.com/MacCracken/abaco)
- **rupa** — the design system: [github.com/MacCracken/rupa](https://github.com/MacCracken/rupa)
- **nazar**, **tanur**, **jalwa** — other AGNOS desktop applications (system monitor, LLM studio, media player)

## License

AGPL-3.0-only
