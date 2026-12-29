# Changelog

All notable changes to Abacus will be documented in this file.

## [Unreleased]

The port to Cyrius 6.7.24, without its window yet: that is 3.0.0, and `docs/development/roadmap.md` has the way there.

### Changed
- Every result is the 64-bit float nearest to the exact value of the text, where it was rounded at every step: one error limit for expressions, conversions and graphs (`docs/adr/001-one-error-limit.md`). Values that differ are in `docs/development/port-conflicts.md`
- `-7 % 3` is 2 and `fract(-2.5)` is 0.5, by the definitions of modulo and fractional part; they were -1 and -0.5
- `-2^2` is -4 and `-5!` is -120, as in standard notation; they were 4 and an error
- A graph is given up after an amount of work and not after 250 ms, so it is the same on every machine
- `x!` has a value for numbers that are not whole
- dhancha 0.13.1 and the five libraries below it are pinned for the window, as the feature `window`, which is on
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
