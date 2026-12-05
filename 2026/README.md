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

### Day 2

Thought a bit and drew a matrix and loop.
Felt I took a sensible approach rather than brute forcing.

Learnt:

- `HashMap<a, b>` is a "dictionary" here.
- Beware with `len()`! `str.len()` counts bytes, `str.chars().count()`
  gives the number of characters in the item.
- Rust has a `zip()` that can zip two iterables instead of using an
  `enumerate()` and accessing one by index.
- If a function takes a reference input then it goes in front of the type,
  but not the variable. `varname: &Vec` not `&varname: &Vec`.
- Use slices instead of vectors for generalisability in functions:
  `&[char]` instead of `&Vec<char>`.
