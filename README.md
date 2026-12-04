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
2025   01     A             1195   212.270 µs
2025   01     B             6770   203.864 µs
2025   02     A      17077011375     7.964 µs
2025   02     B      36037497037    59.057 µs
2025   03     A            16812    30.868 µs
2025   03     B  166345822896410   201.458 µs
2025   04     A             1602   292.650 µs
2025   04     B             9518     1.038 ms
2025   05     A              664   134.539 µs
2025   05     B  350780324308385    38.260 µs
2026   01     A        558775350   142.971 µs
2026   01     B         85599756   152.879 µs
2026   02     A             3604    11.485 µs
2026   02     B             5965    10.220 µs
2026   03     A              398   117.377 µs
2026   03     B             2076     6.745 ms
2026   04     A             7902   334.257 µs
2026   04     B             1928   301.136 µs
                           Total    10.034 ms
```