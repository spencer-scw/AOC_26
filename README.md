# AoC 2026!

Solving the puzzles this year in Rust, my first time writing in this language.

## Day 1 notes
- Both parts run in ~100µs, give or take.
- I just had to remove the Reverse() call in my sort
- `sort_unstable_by_key` because it's supposed to be faster. Is using an out-of-the-tin sort cheating? I don't think so.
- I think the for loop is idiomatic here because it has a side effect.

## Day 2 notes
- Super quick today- part 1's calculator is like 3µs and part 2 is 16µs
- The greediest thing to do is just sorting the input based on index
- Today I used a `shared.rs` file to hold the part 1 solver so I could use it in part 2
- I originally assigned an index of 0 to 'r', but I realized that 6 works the same under euclid modulus, and makes the part 2 sorting just work.
- Rust doesn't wrap modulus for negatives, so I had to use `rem_euclid()` which works the same as Python's `%` (for positive divisors).

## AI usage commitment:
I will not use AI to generate any puzzle code, nor will I ask AI for solutions or help on puzzle scenarios. I am using AI to help me learn Rust; it is acting as a google replacement for me to ask syntax and language questions, make sense of compiler/runtime errors, and to point me at the manual.

