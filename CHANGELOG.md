# Changelog

All notable changes to Abacus will be documented in this file.

## [1.2.1] - 2026-12-31

### Changed
- **On AGNOS the pointer is a text cursor over the line that is typed and over the results**, as it was on Wayland. This takes aethersafha 0.20.0
- setu 0.11.0 → 0.13.0 and cylander 0.3.0 → 0.4.1

### Fixed
- On AGNOS the window keeps its content while it is resized. It could be empty for a frame at any step of a dragged edge
- Abacus tells aethersafha that it is done when it ends, so that it is not taken for a crash on Linux either

## [1.2.0] - 2026-12-29

The theme of the desktop, unless you want another one.

### Added
- **Abacus follows the theme of the AGNOS desktop**: it opens in the one that is shown, and changes with it. This takes aethersafha 0.19.1. A desktop that
  does not say, as any on Wayland, gets MUDRA dark as before
- **A box at the foot of the sidebar** chooses the theme for abacus alone, or the system's again. The choice is kept in `config.json`

### Changed
- ⚠ Without a `theme` in `config.json` it is `system` and no longer `mudra-dark`. Who has one in there keeps it
- Abacus writes `config.json` when a theme is chosen in the window, and only then. Every other setting in it stays, also one that abacus does not know. A file that is no
  JSON object is not touched
- The colours of SHANTA light are rupa's own again: rupa 0.2.3 has the readable ones that abacus had for itself, and a darker gold and green
- cylander 0.2.1 → 0.3.0, setu 0.10.0 → 0.11.0, rupa 0.2.2 → 0.2.3

### Tried
On agnos 1.59.0 in QEMU on 2026-12-29: through all four themes of the desktop; Mudra light chosen in the window with the keys, which stayed when the desktop's
theme changed and was there after closing and starting anew. Not on hardware

## [1.1.1] - 2026-12-29

Shift and Ctrl from an on-screen keyboard, and the window on a small AGNOS machine.

### Fixed
- Shift and Ctrl did nothing on Wayland when they came from an on-screen keyboard, or were held down before the window had the keyboard: `(2+3)*4` arrived as `92=3084`. On aethersafha the same went for a Ctrl that was held before

By [cylander](https://github.com/MacCracken/cylander) 0.2.1 (was 0.2.0):
- On AGNOS without a GPU a window that the settings make larger than 2 MB of pixels, 900 × 600 for one, was never seen. It opens smaller, in its shape. The 800 × 560 without settings was never affected
- On AGNOS a key could repeat for good, and Shift stay down, when its release was lost while abacus was busy
- On aethersafha a window beyond 32 MB, on a screen larger than 4K, ended abacus

## [1.1.0] - 2026-12-28

Copy and paste are back, on aethersafha and on Wayland.

### Added
- Ctrl+C, Ctrl+X, Ctrl+V and Ctrl+A in the three fields. A text of several lines is pasted as one, with blanks between
- A result can be chosen with the pointer, in the lists and below the question, and copied. It is chosen by whole words: the number, its unit, or both. A number that is too long for its line is copied in full
- Ctrl+C with nothing chosen copies the answer, or the result of the entry that the keys are at, and shows what it was

### Changed
- A paste that would make an expression longer than 4096 bytes is refused as a whole, with the reason, and the field stays as it was
- dhancha 0.14.0, cylander 0.2.0 and setu 0.10.0, and new [takhti](https://github.com/MacCracken/takhti) 0.1.0, the clipboard of aethersafha. That needs aethersafha 0.18.6; on an older one everything else works as before

### Worth knowing
- On aethersafha a copy is there after abacus has been closed. On Wayland it goes with the window, as with most programs there

## [1.0.0] - 2026-12-28

Abacus in Cyrius 6.7.24: the engine first, and now the window. It is built for aethersafha, the desktop of AGNOS, and runs
on Wayland as well. It is the release after 2026.12.26: versions are no longer dates.

### Added
- The window on [dhancha](https://github.com/MacCracken/dhancha) and [cylander](https://github.com/MacCracken/cylander): calculator, converter, history and graph, in the four themes, laid out as before
- One static binary of 1.8 MB for each of Linux x86_64, Linux aarch64 and AGNOS, without a library to install

### Not here any more
- Copy and paste: they come back with 1.1.0. Results in the lists cannot be selected until then
- X11, screen readers and scaled screens, which came with egui, and the full text of a long entry while the pointer is on it

### Changed
- Every result is the 64-bit float nearest to the exact value of the text, where it was rounded at every step: one error limit for expressions, conversions and graphs (`docs/adr/001-one-error-limit.md`). Values that differ are in `docs/development/port-conflicts.md`
- `-7 % 3` is 2 and `fract(-2.5)` is 0.5, by the definitions of modulo and fractional part; they were -1 and -0.5
- `-2^2` is -4 and `-5!` is -120, as in standard notation; they were 4 and an error
- A graph is given up after an amount of work and not after 250 ms, so it is the same on every machine
- `x!` has a value for numbers that are not whole
- The wheel zooms the graph with Ctrl and without: aethersafha keeps to itself what is done with Ctrl. A double click brings the graph back to where it began
- The arrow keys, Home, End and the page keys move through a list, and Enter uses the entry. Tab goes on to the next thing and no longer from entry to entry
- Text is in Liberation Sans and Mono of the system, where the fonts of egui were built in
- The libraries of the window are the feature `window`, which is on: `--no-default-features` builds without them
- The Rust version is frozen in `rust-old/`

### Fixed
- `acosh` near 1 was wrong from the tenth digit
- Temperatures were rounded to ten decimals, and accepted up to 1e-10 below absolute zero

## [2026.12.26] - 2026-12-26

Toolchain and dependencies brought up to date, a P(-1) hardening pass, and a new look. The
[audit](docs/audit/2026-12-26-audit.md) has the findings and the evidence.

### Added
- History and settings are persistent, as the README has said from the start: `~/.abacus/history.json` (private, written atomically) and `~/.abacus/config.json` (read only; every setting optional)
- With abaco 1.1: `20!`, `factorial`, `gcd`, `lcm`, `binomial`, `isprime`, `nextprime`, `prevprime`, `totient`, `fib`, `mean`, `median`, `stddev`; products without a sign, as `2 pi`; units of fuel economy, density, luminosity and viscosity, and smaller ones as `ms`, `mW` and `KiB`
- `15% of 230` inside expressions and assignments: `200 + 10% of 50`, `x = 15% of 200`
- Conversions as questions and without a space: `what is 5 km in miles?`, `5km to miles`, `1,000 m to km`; more spellings of units (`metre`, `nautical miles`, `m^2`, `degrees C`)
- The plotter uses the calculator's variables and says why it has nothing to draw. It can be dragged and zoomed to any range, for which it is computed anew
- A setting `theme` for the four themes of rupa, the design system of the AGNOS desktop: `mudra-dark` (the default), `mudra-light`, `shanta-dark` and `shanta-light`
- Results in the lists can be selected and copied
- Tests that drive the interface, random expressions checked against two independent evaluations, and benchmarks (`make bench` had nothing to run)

### Changed
- A new look for all three views. The answer is the largest thing on the screen and stands behind an equals sign in the accent colour, which takes the colour of an alert for an error; everything else begins at one axis. The layout has three sizes, from 520 x 380 up, and stays 1200 points wide in larger windows
- The value and both units of the converter are in one row, with all 18 categories below them
- The history has a heading for each day
- Rust 1.101.0 (was 1.89.0), minimum 1.100; eframe and egui 0.38, egui_plot 0.39 (were 0.31); abaco 1.1 from crates.io (was 0.1 from `../abaco`, which is a Cyrius project now, so abacus did not build)
- abaco's `ai` feature is off and its text parser and history are part of abacus: no HTTP or TLS crates any more, and no async ones but those that accesskit needs. `tokio`, `chrono` (unmaintained) and `anyhow` are no longer used, `jiff` tells the time
- kB, MB, GB, TB and PB are powers of 1000, as in abaco 1.1; they were powers of 1024, which are KiB to PiB now. `1 GB to MB` is 1000 and was 1024
- Spellings that may mean two units are refused, where one was guessed: `Mb`, `kb`, `mhz`, `mw`, `Kn` and others
- Expressions longer than 4096 bytes are refused
- `sign(0)` is 0; it was 1
- Results are shown with up to 15 significant digits, and with an exponent from 1e15 (whole numbers from 2^53) and below 1e-6
- The converter records a conversion once it is complete, not at every key
- Deleting the history asks first. Taking an assignment from the history does not run it again
- The crate has a library beside the binary
- The license is AGPL-3.0-only, as for the other AGNOS desktop applications with a GUI. Releases up to 2026.3.22 stay under GPL-3.0.

### Removed
- The `hoosh_endpoint` setting. Nothing read it, and the README's hoosh gateway for "advanced queries" never existed. The setting is ignored where a file has it

### Fixed
- **Wrong answers without an error**
  - The case of letters was ignored: `5 mW to W` was 5000000, and `Mb`, `mHz` and `Mm` were read as megabyte, megahertz and millimetre
  - 17 conversion factors were cut to six digits: 1 gal was 3.9999979 qt
  - `10% of 50 + 5` was 50.5, `200 / 50%` 0.04 and `4 ^ 50%` 1.27e28
  - `pi = 3` was accepted and then ignored
  - `inf` and `NaN` were results; temperatures below absolute zero were converted
- **Crashes**
  - A long pasted run of signs, powers or parentheses overflowed the stack and ended the process
  - Plotting a large constant, as `6.02e23`, panicked in a debug build, and `1.7e307*x` could not be drawn
- **Interface**
  - The plot field could not be used before the first calculation: the calculator took the focus back in every frame
  - 3 of the converter's 14 categories were outside the window at its default size, 8 at 520 x 380
  - The plot was outside the window beside an empty or a long history, and in small windows
  - Clicks on the text of a recent calculation did nothing
  - The plot joined the two sides of a pole and let it flatten all the rest, missed what lay between its 401 points, and kept its old view for a new expression
  - The old result stayed beside a changed expression; long results ran out of the window
  - Times in the history were UTC without saying so; they are local, or marked where the time zone is not known
  - The swap button showed an empty box, and the unit boxes had no name for screen readers
  - A currency conversion, which has no exchange rates, was shown and recorded as a result
- Variables with a capital letter: after `X = 5`, `X + 1` looked for `x`
- `what's 15% of 847?`, the README's own example, and `2e` or `2exp(1)`
- `cargo deny check` passes: it refused four licenses, and allowed `GPL-3.0`, a deprecated name for GPL-3.0-only
- `scripts/version-bump.sh` wrote any text as the version and depended on the current directory; a failure of cargo went unnoticed

## [2026.3.22] - 2026-03-22

### Added
- Initial scaffold — desktop calculator GUI extracted from abaco workspace
- Calculator panel with expression evaluation (40+ math functions)
- Unit converter panel with 14 categories and 70+ units
- Calculation history with click-to-reuse
- Inline function plotter (f(x) graph via egui_plot)
- Natural language math parsing ("what is 15% of 230", "convert 5 km to miles")
- AGNOS dark theme with teal accent
- Sidebar navigation (Calculator / Converter / History)
