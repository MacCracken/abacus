# 001 — One error limit: every result is the f64 nearest to the exact one

- **Status**: accepted
- **Date**: 2026-12-28

## Context

The goal of the port is accuracy, with one error limit for every function that is never raised. abacus 2026.12.26
computes in f64s and rounds after every step. Each step is good to about one unit in the last place, and a whole
expression to nothing in particular: `0.1 + 0.2 - 0.3` is 5.6e-17, `10 % 0.2` is 0.199999999999999.

abaco 2.11 can do better. Its `src/real.cyr` holds a number as an exact rational, or as a ball that is proven to
contain it, in integer arithmetic alone.

## Decision

**The limit is half a unit in the last place of an f64, for every result**: an expression, a conversion, a point of a
graph. It holds for the whole text and not for each function in it, because a text is taken for the real number it
describes and that number is rounded once. Nothing has a wider limit, and what cannot be had within it is refused.

- **A variable is the f64 it holds.** `x = sqrt(2)` keeps the nearest f64, and `x^2 - 2` is then 2.7e-16.
- **A display text** is that f64 rounded once to 15 significant digits, as before.
- **Two numbers that agree to 1,100 bits are equal.** It is abaco's convention
  ([its ADR 0005](https://github.com/MacCracken/abaco/blob/main/docs/adr/0005-exact-evaluation.md)): it makes `sin(pi)`
  0, and no method decides that for every expression.
- **What stays open is an error**, "This cannot be computed exactly", and never a guess.
- **Work is counted, and time is not looked at.** 2026.12.26 gave up a graph after 250 ms, so a slow machine drew
  another graph than a fast one. Now a graph may take 4·10⁸ of abaco's units of work, about 0.3 s here, and an
  expression 2·10⁹.

**Truth is exact mathematics.** `scripts/oracle/truth.py` makes random texts together with their values, in Python
fractions and MPFR at 6,000 bits, from its own definitions of the functions and units. It reads nothing of abaco, Cyrius
or Rust.

## Consequences

- An expression takes 2 to 25 µs where it took under 1, a graph of `sin(x)` 6 ms where it took 0.1.
- The bits are the same on x86_64, aarch64 and Windows: 6,000 texts and 18 graphs, compared by `scripts/gates.sh`. The
  program is built for AGNOS there and not run.
- Results that differ from 2026.12.26 are in [port-conflicts.md](../development/port-conflicts.md).
