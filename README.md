# AoC 2026!

Solving the puzzles this year in Rust, my first time writing in this language.

## Why AoC, when AI exists?
The thing I like about AoC that keeps me coming back is the feeling that I get when I solve a puzzle. It's not just the satisfaction of solving it, it's the 'aha' moment when the puzzle clicks, and a deeper satisfaction of having learned something new. I like working through these puzzles and I like solving them, precisely because it feels like I'm learning when I do.

Is coding dead? Does *actually* learning Rust matter to me, when I've already vibe-coded tools in it? Is it really that useful to learn to edit quickly in Helix, when at my day job it's a glorified diff viewer? What about the fact that vibe-coding has enabled me to *complete* coding side projects in a day? I never did that before, I got bored too quickly.

Although I've used AI to one-shot (or 10-shot, or whatever) personal projects, I never used AI to one-shot an Advent of Code puzzle, and I never much understood the people that did. A puzzle exists for its own sake—solving it is just for fun*. A software project can be fun to build in some of the same ways, but there's actual value to me in the end result. The pixel art app that actually gets made is more valuable to me than the half-started one, but it does take away some of the learning.

Even if manually coding isn't the fastest way to produce software anymore, it still has (at least) 2 real purposes: fun, and learning. And I do Advent of Code for fun and to learn, so that's why I'm here when AI exists. I want to learn Rust, and I want to solve the AoC puzzles because they're fun. I didn't want to eschew AI entirely for this project though, as I thought it could still speed me up without taking away the chance to learn and do myself. I asked Claude to act as a teacher or mentor that could teach me about Rust idioms, syntax, and structure faster than I'd learn them just by referencing the book.

The next section of this README is a day-by-day journal of my implementations, and occasionally my notable interactions with Claude as I built them. At the end is my AI commitment. It started out small and grew over the first few days to more clearly define what boundaries were being held. This section was written after Day 3, when I made additional edits to that AI commitment. I feel like although the exact boundaries were getting clarified, my actual goals were the same, so I wanted to create this section to clarify what those goals are.

To state those goals directly, I want to:
- Enjoy solving the puzzles, the yearly tradition, and discussing them with friends and people online.
- Learn the basics of Rust.
- Figure out how to use AI as a reference while doing the coding myself, without spoiling puzzles or taking away learning.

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

## Day 4 notes
- My initial algorithm was fast enough I just used it for part 2
- I tried every substring until one passed the check of every time a character of the resulting proposed barcode either matched the input or was the only idea for that question mark, repeated for the length of the substring. I never even try putting letters in, I just say, only '?' and one other letter are allowed to be at every n'th index when the proposed barcode XOR the damaged barcode has a '?'.
- idk i'm tired of explaining myself. I didn't talk to AI about my solution today, part 2 ran in 30ms and that's fast enough for me.

## Day 5 notes
- I spent so long today faffing with the button functionality helpers and deciding how to parse things. I ultimately decided to trim off the brackets and leave things as strings, but I feel like I converted back and forth from int to string more than was necessary on part 1.
- Part 2 used the same helpers but a brand-new algorithm. Instead of using the cartesian products, I kept a 'seen' set, and applied every button to each item in the seen set, pruning anything 5+ digits, and (because it's a set, implicitly) anything already seen, growing the set until the first iteration where it doesn't grow further.
- I wanted to make some kind of object that contained a button that could 'press' itself but I ended up doing it the quick and dirty way.
- 60ms or so for part 2? prob could be reduced

## Day 6 notes
- My parts 1 and 2 only shared a parser, but that's because I was lazy for part 1 and didn't actually untangle the grid.
- My untangling algorithm worked as I imagined it: find any corner, place its two neighbors, and add them to a queue. Loop the queue, adding more neighbors and placing them based on whether they were connected to the next item in the queue. The result is an untangling starting from one corner and resolving along a diagonal "frontier".
- I spent a while trying to dream up how to do a rotate, transform, and flip in matrix math that would map the untangled grid onto the output space. I Claude whether there was a way to transform and rotate in one matrix and it mentioned affine matrices. But as I was looking more up about affine matrices I realized that some simple linear algebra could yield me the transformation matrix directly:
- if P is the starting 3 points in columns (the places where my untangling actually put them), Q is the desired points, and M is the transformation that turns P -> Q, M * P = Q so M = Q * P^-1. I can transform the output point by M and get the result directly.
- My part 2 runs in just under a millisecond.

## Day 7 notes
- I hate this kind of puzzle. Every year it makes me angry because I spend all this time on a recursive or whatever kind of solver and then it turns out you're supposed to plug it into a solver library. It took me hours to finish it today and I got a lot of help that I normally avoid:
  - AoC Threads on Tildes/Reddit
  - More AI help with the linear algebra. I wrote the code to build the matrix but I had to look up how you setup a matrix for solving the system
  - I had no idea what solver to use, and `lu()` wasn't working because the system isn't square. I had to straight up ask claude to tell me what I was missing.
  - I definitely moved the line for AI/external help on this puzzle because after 2 days working on it I just wanted it to be over.

## Day 8 notes
- Thanks to looking at Reddit yesterday, I saw someone say they ran out of system memory trying to allocate an enormous string, so I built the fast solution for part 1 from the get-go:
- If you *correctly* compute the triangle number and the inverse function of the triangle number, you can totally work out analytically where an index's original string source was.
- Most of my time today was spent creating my triangle number and inverse implementations. For some reason, the rounding and off-by-one stuff was tripping me up for a while. I ended up taking a risk on floating point numbers and using f64 sqrt(), which would break down at larger numbers than the part 2 uses.
- Both parts together run in about 5µs. 

## AI usage commitment:
### TL;DR:
- This journal is 100% hand-written by me.
- All puzzle solutions are 100% hand-written by me, including the Rust files of the template they're bootstrapped from.
- The `cargo-day` bootstrap script is written by Claude.

### Details:

I will not use AI to generate any puzzle code or anything in this README, nor will I ask AI for solutions, help, or hints on puzzle scenarios before I have both stars. After both stars, I only want hints and pointers, not solutions. I am using AI to help me learn Rust; it is acting as a google replacement for me to ask syntax and language questions, make sense of compiler/runtime errors, and to point me at the manual.

Once I have both stars for a day, I'll ask Claude to review my code for Rust idiom and cleanliness. I'll apply suggestions I like (by hand) to help me to learn the style of Rust, and syntax tricks I didn't know before. Also at this point I can ask about and discuss my algorithm. If I do, I'll make sure to put my original solution in a separate commit from any reworks (again, done by hand), and I'll keep it to hints and questions rather than outright solutions (and never copy-paste ready code.)

Claude generated the cargo-day bootstrap script that copies the daily template and grabs my puzzle input. I wrote the Rust solution file templates myself by hand, but Claude created the template `Cargo.toml` file (which I added the `utils` dependency to), added `"template"` to the members in the root `Cargo.toml`, which was otherwise written by me, and made some edits to the `.gitignore`. (It really wants me to be precise about this, and that's a good thing in my opinion :))

### Why:

I want to clarify the reasoning behind some changes/additions I've made to this commitment. Each change helped align the commitment with my goal:
- Writing the bootstrap script was originally something that I wanted to do myself, in Rust. I've done it before, but I also wanted it working before day 1 opened, and Claude pointed out it would be simpler as a quick bash script. I decided not to write this script myself. This would fall for me firmly in the camp of "having this tool is more important to me than the process of writing it." Claude suggested that I write one in Rust after solving a few puzzles and getting a better understanding of how Rust works, and I still think that's a good idea. I also learned from Claude that if it was called `cargo-day` I could invoke it with `cargo day`, which I don't know if I would have learned otherwise.
- No paste-ready code was a line we drew after day 1, when I asked for a multi-step process and wrote Claude's implmentation essentially line-for-line. Claude flagged this to me and I didn't like that I had done that. It had deprived me of learning, but when I went back and redid it myself, I learned more about how the sorting function works, which directly helped me in both day 2 and day 3.
- No hints before getting both stars is my strictest rule, and it's there to protect the 'aha' moment from being spoiled.
- Hints after both stars came because I felt like I could still learn more after solving the puzzle. Instead of leaving my Day 3 solution as-is, some pointers from Claude led to another whole chain of optimizations and improvements that taught me more about Rust's builtin structures and about the shape of the problem itself. These hints don't feel like spoilers because I already solved it and want to think about optimization.
- Claude made edits to set up the repo and development environment. I was okay with this. To me it's akin to using a 3rd party bootstrapping package, only it can explain itself to me. I wanted to write all the Rust myself, which is why I wrote my own Rust source templates.

*this em dash was added by me. Well, technically it was a hyphen that Claude wanted me to turn into an em dash, so I did.
