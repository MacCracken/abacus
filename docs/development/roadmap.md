# Roadmap

## 3.0.0: the window

On dhancha 0.13.1 for the widgets and [cylander](https://github.com/MacCracken/cylander) for the window, so on aethersafha
first and on Wayland second. Nothing is in the way but cylander's release: [desktop-gaps.md](desktop-gaps.md). With it go
one line in aethersafha's launcher, one in agnos's `stage-tools.sh`, and the recipe in zugot.

## 3.1.0: the clipboard

A message in setu, its handling in aethersafha, then cylander on both desktops, then copy and paste in dhancha's text field.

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
