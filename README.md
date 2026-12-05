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
2025   01     A             1195   207.370 µs
2025   01     B             6770   207.463 µs
2025   02     A      17077011375     7.861 µs
2025   02     B      36037497037    59.443 µs
2025   03     A            16812    31.389 µs
2025   03     B  166345822896410   192.081 µs
2025   04     A             1602   268.979 µs
2025   04     B             9518     1.304 ms
2025   05     A              664   144.863 µs
2025   05     B  350780324308385    37.609 µs
2025   06     A    6295830249262    98.712 µs
2025   06     B    9194682052782    95.938 µs
2025   07     A             1640    90.571 µs
2025   07     B   40999072541589    67.123 µs
2025   08     A           244188     4.877 ms
2025   08     B       8361881885    17.472 ms
2026   01     A        558775350    60.155 µs
2026   01     B         85599756    58.937 µs
2026   02     A             3604     6.509 µs
2026   02     B             5965     6.369 µs
2026   03     A              398    64.488 µs
2026   03     B             2076     3.822 ms
2026   04     A             7902   194.103 µs
2026   04     B             1928   169.357 µs
                           Total    29.544 ms
```