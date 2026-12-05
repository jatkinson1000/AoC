# Advent of Code 2026

## Overview

Trying in Rust again for some learning.

Not competitive this year, if competitveness even means anything here any more.

## Diary

### Day 1

Straightforward enough. Realised how much one has to write to implement
ideas in compiled languages. Third run at this, possibly getting more of a
feeling for `&`, though more experienced developers inform me sometimes they
just do as the compiler says. Still not wild about non-explicit return.

Learnt:

- Use `sort_by_key()` instead of `sort_by()`. The latter requires writing a
  sorting rule whilst the former just requires what to sort by.
- use `vec.sort_by_key(|a| a.1)` to replace
  `indexed.sort_by(|a, b| b.1.cmp(&a.1));  indexed.reverse();`
- Chaining methods is nice. Used `.iter()`, `.enumerate()`, `.map()`,
  `.collect()`, `.product()`.
  - `.collect()` often used to pull an iterable back into a vector or similar.
