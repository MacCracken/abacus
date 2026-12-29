# Roadmap

## After 1.0.0

- **Try it on AGNOS, and on a Wayland desktop with a screen.** So far it has run against aethersafha's protocol and against
  libwayland-server, both in tests.
- One line in aethersafha's launcher, one in agnos's `stage-tools.sh`, and the recipe in zugot, which still builds the Rust
  version. They need the release.

## 1.1.0: the clipboard

Decided on 2026-12-28: the clipboard of aethersafha is a library of its own, and abacus only adds it. What follows is the
shape proposed for it, from the sources of setu 0.9.2, aethersafha 0.18.5 and agnos 1.59.0; nothing of it is built.

- **It uses the connection a program has.** On AGNOS that is the one channel it was started with, and it cannot open another.
- **The desktop keeps the text**, so that a copy outlives its program (aethersafha's own plan). Only the program that has the
  keyboard may copy or ask for it.
- **The text goes over that connection, in pieces**, and not through a shared buffer: any program may read those by their
  number, and a password is copied too.
- **Old and new go together.** The desktop says when there is a clipboard, a program that hears nothing asks for nothing, and
  both sides pass over a message they do not know.
- **Ctrl+C, X, V and A reach a program that asks for them** with a flag at its start. aethersafha keeps every other chord with
  Ctrl, and a program without the flag sees no change.

| Where | What | Version |
|---|---|---|
| setu | The messages and the flag | 0.10.0 |
| the library | Both ends: what a program calls, and what the desktop keeps | 0.1.0 |
| aethersafha | Keeps the text by the library, hands the chords on | its next |
| cylander | `cyl_copy` and `cyl_paste`: the library on aethersafha, Wayland's own clipboard there | 0.2.0 |
| dhancha | The keys in a text field, over whatever its source offers | 0.14.0 |
| abacus | Adds the library, and results in the lists can be copied again | 1.1.0 |

## Models that are simple on purpose, and better ones

They are ported as they are.

| Now | Better |
|---|---|
| A variable holds an f64, so `x = sqrt(2)` then `x^2 - 2` is 2.7e-16 | Keep the exact number, or the text it came from. Needs a rule for `x = x + 1` a thousand times over |
| 15 digits are shown, rounded from the f64 | Round the exact number to the digits shown, and offer more of them: `2^53 + 1` is known exactly and shows as 9.00719925474099e15 |
| The plotter finds poles and jumps by halving where the graph rises | Evaluate over an interval with abaco's balls, which proves a break or its absence |
| `200 + 10%` is 200.1 | Pocket calculators say 220. A choice of meaning, not an error |
| `stddev` is that of the numbers themselves | Add the one for a sample. abaco has it (`sstdev`) |
| The year is 365.25 days | Offer the mean Gregorian year, 365.2425 days, beside it |
| The calorie is the thermochemical one, the BTU that of the International Table | Offer both of each, by name |
| The category "Luminosity" holds lux, foot-candle and phot | They measure illuminance. Rename it |

## To ask of abaco

- A sign that binds looser than `^`, as in standard notation, a percent sign that belongs to its own number, `% of`, and names in any case, so that our grammar can go.
- Exact ratios in the unit registry, and 273.15 exactly, so that our unit table can go.
- A public way to run its exact numbers under another parser.
- `binomial`, `lcm`, `fib` and `factorial` past an i64 in `Evaluator_eval_exact`.

## Later

- abaco's other functions: `gamma`, `erf`, `cbrt`, `hypot`, comparisons, bits.
- Exchange rates. abaco has the client; there is no source of rates.
- Two instances that run at once overwrite each other's history.
