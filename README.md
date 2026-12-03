# AoC 2026!

Solving the puzzles this year in Rust, my first time writing in this language.

## Day 1 notes
- Both parts run in ~100µs, give or take.
- I just had to remove the Reverse() call in my sort
- `sort_unstable_by_key` because it's supposed to be faster. Is using an out-of-the-tin sort cheating? I don't think so.
- I think the for loop is idiomatic here because it has a side effect.
- I was still refining my AI policy, and got too much of a code-ready snippet for sorting from Claude, which I duplicated. When Claude called me out on this, we decided it would not give me assembled, copy-paste code snippets anymore, and I deleted that section of code and rewrote it, at Claude's suggestion. In doing that rewrite, I actually learned about how the key argument works in `sort_by_key`, that the sorting functions sort inplace and can't be chained with other operations, and what the `Reverse()` call was actually doing (and removed it in favor of plain negation.) 

## Day 2 notes
- Super quick today- part 1's calculator is like 3µs and part 2 is 16µs
- The greediest thing to do is just sorting the input based on index
- Today I used a `shared.rs` file to hold the part 1 solver so I could use it in part 2
- I originally assigned an index of 0 to 'r', but I realized that 6 works the same under euclid modulus, and makes the part 2 sorting just work.
- Rust doesn't wrap modulus for negatives, so I had to use `rem_euclid()` which works the same as Python's `%` (for positive divisors).

## Day 3 notes
### initial solution
- Part 1 was pretty easy when I just checked if every cell was a top-left corner. This assumption bit me in part 2, when my rotation logic was double-counting grid-aligned squares flipped symmetrically over the line x = y. It was doing this because my logic that enumerates the four corners of a rotated square was exactly undone by the inverse coordinates. I don't think I handled this in the most efficient way, but I just kept a hash set of all found boxes (with points sorted) so that I couldn't keep the same box twice.
- I'm feeling like I need an easier way to build the test cases when there are so many, since writing all those files was kind of a pain.
- I can't escape the feeling that there's a trick to part 2 that I'm missing: My solution took 90ms to run, due to the O(n^2*m^2) loop that at worst case builds a brand new vector of tuples, sorts it, and inserts it into the HashSet.
- I didn't put the parser into my shared utilities, but I will as soon as I see another puzzle where there's a 1 bit grid as the input, since this time I just used a set of points rather than storing the whole sparse grid.

### post-refinement
- Instead of checking every grid point in the eligible quadrant for the next clockwise corner, I switched to enumerating over the set of trees. This took me to ~50ms.
- I figured out a better solution to my grid-aligned problem: exclude if the next corner is not in (x > 0, y >= 0). The next clockwise corner has to be in this range, assuming we're starting with the top corner (and top left if grid-aligned). This got me to ~15ms
- Iterating the HashSet is slow compared to a Vec because the memory is not contiguous, so I made the parser to build a Vec and HashSet at once, so I could walk a Vec of trees, while using the HashSet to check membership of the remaining 2 points via its fast lookup. This got me to ~5ms
- All of these small optimizations ended up making the algorithm ~20x faster, without changing the basic idea of a clockwise walk.
 

## AI usage commitment:
### TL;DR:
- This journal is 100% hand-written by me.
- All puzzle solutions are 100% hand-written by me, including the Rust files of the template they're bootstrapped from.
- The `cargo-day` bootstrap script is written by Claude.

### Details:

I will not use AI to generate any puzzle code or anything in this README, nor will I ask AI for solutions, help, or hints on puzzle scenarios. I am using AI to help me learn Rust; it is acting as a google replacement for me to ask syntax and language questions, make sense of compiler/runtime errors, and to point me at the manual.

Once I have both stars for a day, I'll ask Claude to review my code for Rust idiom and cleanliness. I'll apply suggestions I like (by hand) to help me to learn the style of Rust, and syntax tricks I didn't know before. Also at this point I can ask about and discuss my algorithm. If I do, I'll make sure to put my original solution in a separate commit from any reworks (again, done by hand), and I'll keep it to hints and questions rather than outright solutions (and never copy-paste ready code.)

Claude generated the cargo-day bootstrap script that copies the daily template and grabs my puzzle input. I wrote the Rust solution file templates myself by hand, but Claude created the template `Cargo.toml` file (which I added the `utils` dependency to), added `"template"` to the members in the root `Cargo.toml`, which was otherwise written by me, and made some edits to the `.gitignore`. (It really wants me to be precise about this, and that's a good thing in my opinion :))
