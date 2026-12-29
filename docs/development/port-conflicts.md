# Where abacus 2026.12.26 (Rust) and the accurate value differ

Both values of every kind of conflict met in the port. The Rust values were printed by the Rust engine itself. The
accurate ones are from exact mathematics (`scripts/oracle/truth.py`), and the port gives them. Of 34,680 random texts
that have a value, the Rust engine showed another number for 4.5 % and refused 4.9 %. Those texts are hard on purpose:
typed sums are mostly right in both.

## 1. Rounding at every step

| Text | Rust | Accurate |
|---|---|---|
| `0.1 + 0.2 - 0.3` | 5.55111512312578e-17 | 0 |
| `1e16 + 1 - 1e16` | 0 | 1 |
| `floor(4.35 * 100)` | 434 | 435 |
| `10 % 0.2` | 0.199999999999999 | 0 |
| `1e16 % pi` | 2.6372424324143 | 2.24742524916237 |
| `13! % e` | 0.181983054536145 | 0.181982723368377 |
| `sqrt(2)^2 - 2` | 4.44089209850063e-16 | 0 |
| `sin(pi)` | 1.22464679914735e-16 | 0 |
| `tan(pi / 4) - 1` | -1.11022302462516e-16 | 0 |
| `1.1^100` | 13780.6123398224 | 13780.6123398223 |
| `1 / (0.1 + 0.2 - 0.3)` | 1.8014398509482e16 | error: division by zero |
| `tan(pi / 2)` | 1.63312393531954e16 | error: undefined, it is a pole |

## 2. A formula that loses digits

| Text | Rust | Accurate |
|---|---|---|
| `acosh(1.0000001)` | 0.000447213591903735 | 0.000447213591773178 |

## 3. Temperatures

The Rust converter rounded to ten decimals to hide its noise, and let through what is up to 1e-10 below absolute zero.

| Text | Rust | Accurate |
|---|---|---|
| `-1 F to C` | -18.3333333333 °C | -18.3333333333333 °C |
| `1e-11 C to K` | 273.15 K | 273.15000000001 K |
| `-17.7777777777777 C to F` | 0 °F | 1.4e-13 °F |
| `-273.1500000000001 C to F` | -459.67 °F | error: below absolute zero |

## 4. By definition

These have no error of rounding. The two programs follow different definitions, and the port takes the one that a source gives for
the word.

| Text | Rust | Port | Source |
|---|---|---|---|
| `-7 % 3` | -1 | 2 | modulo is a − b⌊a/b⌋: Knuth, *The Art of Computer Programming* 1, 1.2.4 |
| `7 % (-3)` | 1 | -2 | the same |
| `fract(-2.5)` | -0.5 | 0.5 | {x} = x − ⌊x⌋: Graham, Knuth, Patashnik, *Concrete Mathematics*, 3.1 |
| `atan2(-0, -1)` | -3.14159265358979 | 3.14159265358979 | −0 is 0, and the angle of (−1, 0) is π |
| `-2^2` | 4 | -4 | standard notation, in which a power binds tighter than a sign (decided 2026-12-28) |
| `-5!` | error | -120 | the same |

abaco still has 4 for `-2^2`, and documents it.

## 5. A value where there was an error

| Text | Rust | Accurate |
|---|---|---|
| `1e308 * 10 / 10` | too large | 1e308 |
| `171! / 170!` | needs 0 to 170 | 171 |
| `atan(2^10000)` | too large | 1.5707963267949 |
| `3.5!` | needs whole numbers | 11.6317283965674, Γ(4.5) |
| `fib(94)` | needs 0 to 93 | 1.97402742198682e19 |
| `isprime(9007199254740993)` | none past 2^53 | 0 |
| `nextprime(9007199254740881) - 9007199254740881` | none past 2^53 | 116 |
| `totient(9007199254740881) + totient(9007199254740881)` | too long to compute | 1.80143985094818e16 |

## 6. The same error, with a true reason

`0^-1` was "Result is too large" and is "Result is undefined". `171!` was "factorial requires integer 0..=170" and is
"Result is too large".

## 7. Graphs

- Rust gave up after 250 ms, by the clock, so a graph depended on the machine. The port counts work instead.
- On the grid, x is the round number itself: `1/(x - 0.3)` has its pole at 0.3 and `floor(10x)` is 3 there, where the
  nearest f64 gives 2.
- `x!` was a point at every whole number and is the curve of Γ(x + 1) with its poles.

## Not conflicts of value

- `0x10` and `1_000` are read as 16 and 1000, by abaco's tokenizer. They were errors.
- A name twice in `config.json` makes the file no JSON object, so all settings have their defaults. Rust took the last.
- The window sizes in `config.json` are rounded to whole points.
