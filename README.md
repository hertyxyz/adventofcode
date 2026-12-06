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
2025   01     A             1195   140.072 µs
2025   01     B             6770   156.640 µs
2025   02     A      17077011375     5.766 µs
2025   02     B      36037497037    41.069 µs
2025   03     A            16812    21.217 µs
2025   03     B  166345822896410   131.083 µs
2025   04     A             1602   196.292 µs
2025   04     B             9518   708.117 µs
2025   05     A              664    59.279 µs
2025   05     B  350780324308385    18.169 µs
2025   06     A    6295830249262    51.353 µs
2025   06     B    9194682052782    45.239 µs
2025   07     A             1640    55.103 µs
2025   07     B   40999072541589    45.422 µs
2025   08     A           244188     5.586 ms
2025   08     B       8361881885    20.018 ms
2026   01     A        558775350    73.239 µs
2026   01     B         85599756    65.728 µs
2026   02     A             3604     7.646 µs
2026   02     B             5965     6.873 µs
2026   03     A              398    72.517 µs
2026   03     B             2076     4.413 ms
2026   04     A             7902   203.460 µs
2026   04     B             1928   176.960 µs
2026   05     A            23141    10.272 µs
2026   05     B         40354128     1.255 ms
2026   06     A             1252   798.844 µs
2026   06     B           420040   684.794 µs
                           Total    35.047 ms
```