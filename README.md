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
2025   01     A             1195   214.762 µs
2025   01     B             6770   214.096 µs
2025   02     A      17077011375     7.689 µs
2025   02     B      36037497037    60.482 µs
2025   03     A            16812    31.620 µs
2025   03     B  166345822896410   194.910 µs
2025   04     A             1602   241.887 µs
2025   04     B             9518   908.344 µs
2025   05     A              664    74.531 µs
2025   05     B  350780324308385    23.222 µs
2025   06     A    6295830249262    66.327 µs
2025   06     B    9194682052782    63.677 µs
2025   07     A             1640    70.643 µs
2025   07     B   40999072541589    61.449 µs
2026   01     A        558775350    78.706 µs
2026   01     B         85599756    90.937 µs
2026   02     A             3604    10.094 µs
2026   02     B             5965     9.199 µs
2026   03     A              398    82.649 µs
2026   03     B             2076     5.184 ms
2026   04     A             7902   254.845 µs
2026   04     B             1928   223.100 µs
                           Total     8.167 ms
```