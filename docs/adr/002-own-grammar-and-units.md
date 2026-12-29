# 002 — Keep our own grammar and unit table on top of abaco's exact numbers

- **Status**: accepted
- **Date**: 2026-12-28

## Context

`Evaluator_eval_exact` is what [ADR 001](001-one-error-limit.md) needs, but its grammar and its unit registry are not what
abacus does:

- it reads `200 / 50%` as (200 / 50)%, 0.04. A percent sign stands for the number 0.01 (NIST SP 811, 2008), so 50% is
  0.5 and the quotient is 400, as abacus has it;
- it has no `15% of 230`, and matches `Sin` and `Pi` in one case only;
- its whole-number functions end at an i64, so `binomial(100, 50)` is refused;
- its unit factors have 107 bits and its zero of the Kelvin scale is an f64: 300 K is 26.850000000000023 °C there.

## Decision

`src/engine.cyr` parses, as `engine.rs` did, and calls the steps of abaco's own exact parser for the arithmetic.
`src/units.cyr` has each factor as the decimal or the quotient that defines it, and converts with one rounding.

The steps (`_ex_*`, `_xr_*`, `_eval_*`) are private to abaco. `cyrius.lock` holds the version they were read in. A later
abaco that renames one does not compile; one that changes what a step means is caught by the oracle.

The functions are those of 2026.12.26 and no others. abaco has some thirty more.

## Consequences

- Moving to a new abaco means running `scripts/gates.sh`, not only building.
- The unit table is a second one beside abaco's. It goes when abaco keeps exact ratios
  ([roadmap](../development/roadmap.md)).
