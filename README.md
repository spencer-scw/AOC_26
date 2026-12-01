# AoC 2026!

Solving the puzzles this year in Rust, my first time writing in this language.

## Day 1 notes
- Both parts run in ~100µs, give or take.
- I just had to remove the Reverse() call in my sort
- `sort_unstable_by_key` because it's supposed to be faster. Is using an out-of-the-tin sort cheating? I don't think so.
- I think the for loop is idiomatic here because it has a side effect.

## AI usage commitment:
I will not use AI to generate any puzzle code, nor will I ask AI for solutions or help on puzzle scenarios. I am using AI to help me learn Rust; it is acting as a google replacement for me to ask syntax and language questions, and to point me at the manual.

