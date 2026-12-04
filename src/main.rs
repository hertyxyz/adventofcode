#![allow(unused_imports)]

use anyhow::{Context, Result, bail};
use std::{
    env, fs,
    path::PathBuf,
    process::ExitCode,
    time::{Duration, Instant},
};

type Solver = fn(&str) -> Result<usize>;

include!(concat!(env!("OUT_DIR"), "/puzzle_modules.rs"));

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Part {
    A,
    B,
}

impl Part {
    fn parse(value: &str) -> Result<Self> {
        match value.to_ascii_lowercase().as_str() {
            "a" | "1" => Ok(Self::A),
            "b" | "2" => Ok(Self::B),
            _ => bail!("part must be A, B, 1, or 2"),
        }
    }

    fn label(self) -> char {
        match self {
            Self::A => 'A',
            Self::B => 'B',
        }
    }
}

struct Sample {
    part: Part,
    input: &'static str,
    expected: usize,
}

struct Puzzle {
    year: u16,
    day: u8,
    part: Part,
    solve: Solver,
    samples: &'static [Sample],
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error:#}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<()> {
    let args = env::args().skip(1).collect::<Vec<_>>();
    if args.is_empty() || matches!(args[0].as_str(), "-h" | "--help") {
        print_help();
        return Ok(());
    }

    let puzzles = all_puzzles();
    if args[0] == "list" {
        for puzzle in puzzles {
            println!("{} {:02}{}", puzzle.year, puzzle.day, puzzle.part.label());
        }
        return Ok(());
    }
    if matches!(args[0].as_str(), "benchmark" | "bench") {
        if args.len() != 1 {
            bail!("benchmark does not accept arguments");
        }
        return benchmark(&puzzles);
    }

    if args.len() < 3 || args.len() > 4 {
        bail!("expected YEAR DAY PART [INPUT]; run with --help for usage");
    }

    let year = args[0].parse::<u16>().context("invalid year")?;
    let day = args[1].parse::<u8>().context("invalid day")?;
    let part = Part::parse(&args[2])?;
    let puzzle = puzzles
        .into_iter()
        .find(|p| p.year == year && p.day == day && p.part == part)
        .with_context(|| format!("no solver for {year} day {day:02}{}", part.label()))?;

    check_samples(&puzzle)?;

    let input_path = args
        .get(3)
        .map_or_else(|| default_input_path(year, day), PathBuf::from);
    let input = fs::read_to_string(&input_path)
        .with_context(|| format!("could not read input {}", input_path.display()))?;

    let started = Instant::now();
    let answer = (puzzle.solve)(&input)?;
    let elapsed = started.elapsed();

    println!("{answer}");
    eprintln!(
        "✓ samples passed; {} day {day:02}{} solved in {elapsed:?}",
        year,
        part.label()
    );
    check_known_answer(year, day, part, answer)?;
    Ok(())
}

fn benchmark(puzzles: &[Puzzle]) -> Result<()> {
    let mut rows = Vec::new();
    let mut total = Duration::ZERO;

    for puzzle in puzzles {
        check_samples(puzzle).with_context(|| {
            format!(
                "{} day {:02}{} failed its samples",
                puzzle.year,
                puzzle.day,
                puzzle.part.label()
            )
        })?;

        let input_path = default_input_path(puzzle.year, puzzle.day);
        let input = fs::read_to_string(&input_path)
            .with_context(|| format!("could not read input {}", input_path.display()))?;
        let started = Instant::now();
        let answer = (puzzle.solve)(&input).with_context(|| {
            format!(
                "{} day {:02}{} returned an error",
                puzzle.year,
                puzzle.day,
                puzzle.part.label()
            )
        })?;
        let elapsed = started.elapsed();
        total += elapsed;
        rows.push((puzzle, answer, elapsed));
    }

    let answer_width = rows
        .iter()
        .map(|(_, answer, _)| answer.to_string().len())
        .max()
        .unwrap_or(6)
        .max(6);
    let runtime_width = rows
        .iter()
        .map(|(_, _, elapsed)| format_duration(*elapsed).len())
        .chain(std::iter::once(format_duration(total).len()))
        .max()
        .unwrap_or(7)
        .max(7);

    println!(
        "{:<4}  {:>3}  {:>4}  {:>answer_width$}  {:>runtime_width$}",
        "Year", "Day", "Part", "Answer", "Runtime"
    );
    println!(
        "{:-<4}  {:-<3}  {:-<4}  {:-<answer_width$}  {:-<runtime_width$}",
        "", "", "", "", ""
    );
    for (puzzle, answer, elapsed) in rows {
        println!(
            "{:<4}  {:>3}  {:>4}  {:>answer_width$}  {:>runtime_width$}",
            puzzle.year,
            format!("{:02}", puzzle.day),
            puzzle.part.label(),
            answer,
            format_duration(elapsed)
        );
    }
    println!(
        "{:>4}  {:>3}  {:>4}  {:>answer_width$}  {:>runtime_width$}",
        "",
        "",
        "",
        "Total",
        format_duration(total)
    );
    Ok(())
}

fn default_input_path(year: u16, day: u8) -> PathBuf {
    PathBuf::from(format!("inputs/{year}/day{day:02}.txt"))
}

fn format_duration(duration: Duration) -> String {
    if duration.as_secs() > 0 {
        format!("{:.3} s", duration.as_secs_f64())
    } else if duration.as_millis() > 0 {
        format!("{:.3} ms", duration.as_secs_f64() * 1_000.0)
    } else if duration.as_micros() > 0 {
        format!("{:.3} µs", duration.as_secs_f64() * 1_000_000.0)
    } else {
        format!("{} ns", duration.as_nanos())
    }
}

fn check_samples(puzzle: &Puzzle) -> Result<()> {
    for (index, sample) in puzzle
        .samples
        .iter()
        .filter(|sample| sample.part == puzzle.part)
        .enumerate()
    {
        let actual = (puzzle.solve)(sample.input)
            .with_context(|| format!("sample {} returned an error", index + 1))?;
        if actual != sample.expected {
            bail!(
                "sample {} failed: expected {}, got {}",
                index + 1,
                sample.expected,
                actual
            );
        }
    }
    Ok(())
}

fn check_known_answer(year: u16, day: u8, part: Part, actual: usize) -> Result<()> {
    let path = PathBuf::from(format!(
        "answers/{year}/day{day:02}{}.txt",
        part.label().to_ascii_lowercase()
    ));
    if !path.exists() {
        eprintln!("  no known answer at {}; not checked", path.display());
        return Ok(());
    }

    let expected = fs::read_to_string(&path)
        .with_context(|| format!("could not read expected answer {}", path.display()))?
        .trim()
        .parse::<usize>()
        .with_context(|| format!("invalid answer in {}", path.display()))?;
    if actual != expected {
        bail!("answer check failed: expected {expected}, got {actual}");
    }
    eprintln!("✓ final answer matches {}", path.display());
    Ok(())
}

fn all_puzzles() -> Vec<Puzzle> {
    let mut puzzles = Vec::new();
    include!(concat!(env!("OUT_DIR"), "/puzzle_registrations.rs"));
    puzzles.sort_by_key(|p| {
        (
            p.year,
            p.day,
            match p.part {
                Part::A => 0,
                Part::B => 1,
            },
        )
    });
    puzzles
}

fn print_help() {
    println!(
        "\
Advent of Code runner

USAGE:
  cargo run -- YEAR DAY PART [INPUT]
  cargo run -- list
  cargo run --release -- benchmark

PART is A/B or 1/2. INPUT defaults to inputs/YEAR/dayDD.txt.
Samples registered by the puzzle are checked before the real input is solved.
If answers/YEAR/dayDDa.txt (or b) exists, the final answer is checked too.
Benchmark runs every discovered solution using its default input."
    );
}
