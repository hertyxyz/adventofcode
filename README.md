# Advent of Code solves

If a day isn't here, I probably haven't moved it here yet.

Each puzzle day is a single file:

```text
src/years/y2026/day01.rs
inputs/2026/day01.txt
answers/2026/day01a.txt
answers/2026/day01b.txt
```

`build.rs` discovers `yYYYY/dayDD.rs` files automatically. To create a new day, you
only need to add a new file; copy another day, replace the sample data and solver
functions, and it will be able to be started by the runner.

## Run

```sh
cargo run -- 2026 1 a
cargo run -- 2026 1 b path/to/input.txt
cargo run -- list
cargo run --release -- benchmark
cargo test
```

The `cargo test` command checks every file against the sample data. If it's getting
in the way, swap out the sample answer with a 0, and return Ok(0) from the solver
function.

## Benchmark

Output of benchmarks (release mode) as of the latest commit (if I remember to update it).

```text
Year  Day  Part           Answer      Runtime
----  ---  ----  ---------------  -----------
2025   01     A             1195   204.945 µs
2025   01     B             6770   196.244 µs
2025   02     A      17077011375     7.139 µs
2025   02     B      36037497037    52.406 µs
2025   03     A            16812    28.246 µs
2025   03     B  166345822896410   171.681 µs
2025   04     A             1602   237.701 µs
2025   04     B             9518   917.983 µs
2025   05     A              664    76.783 µs
2025   05     B  350780324308385    23.218 µs
2025   06     A    6295830249262    66.746 µs
2025   06     B    9194682052782    61.790 µs
2025   07     A             1640    78.110 µs
2025   07     B   40999072541589    63.588 µs
2025   08     A           244188     4.257 ms
2025   08     B       8361881885    17.185 ms
2026   01     A        558775350    63.759 µs
2026   01     B         85599756    61.463 µs
2026   02     A             3604     7.062 µs
2026   02     B             5965     6.349 µs
2026   03     A              398    64.100 µs
2026   03     B             2076     4.375 ms
2026   04     A             7902   195.243 µs
2026   04     B             1928   165.522 µs
2026   05     A            23141     9.471 µs
2026   05     B         40354128     1.220 ms
                           Total    29.798 ms
```