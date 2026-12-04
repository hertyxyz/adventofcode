use std::{
    env, fs,
    path::{Path, PathBuf},
};

fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let years_dir = manifest_dir.join("src/years");
    println!("cargo:rerun-if-changed={}", years_dir.display());

    let mut years = directories(&years_dir)
        .into_iter()
        .filter_map(|path| {
            let name = path.file_name()?.to_str()?.to_owned();
            let year = name.strip_prefix('y')?.parse::<u16>().ok()?;
            Some((year, name, path))
        })
        .collect::<Vec<_>>();
    years.sort_by_key(|(year, _, _)| *year);

    let mut modules = String::new();
    let mut registrations = String::new();
    for (year, module, path) in years {
        let mut days = rust_files(&path)
            .into_iter()
            .filter_map(|path| {
                let stem = path.file_stem()?.to_str()?.to_owned();
                let day = stem.strip_prefix("day")?.parse::<u8>().ok()?;
                Some((day, stem))
            })
            .collect::<Vec<_>>();
        days.sort_by_key(|(day, _)| *day);

        modules.push_str(&format!("mod {module} {{\n"));
        for (_, day_module) in &days {
            let source = path.join(format!("{day_module}.rs"));
            modules.push_str(&format!(
                "    #[path = {source:?}] pub(crate) mod {day_module};\n"
            ));
        }
        modules.push_str("}\n\n");

        for (day, day_module) in days {
            registrations.push_str(&format!(
                "crate::{module}::{day_module}::register(&mut puzzles, {year}, {day});\n"
            ));
        }
    }

    fs::write(
        PathBuf::from(env::var("OUT_DIR").unwrap()).join("puzzle_modules.rs"),
        modules,
    )
    .unwrap();
    fs::write(
        PathBuf::from(env::var("OUT_DIR").unwrap()).join("puzzle_registrations.rs"),
        format!("{{\n{registrations}}}"),
    )
    .unwrap();
}

fn directories(path: &Path) -> Vec<PathBuf> {
    fs::read_dir(path)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .collect()
}

fn rust_files(path: &Path) -> Vec<PathBuf> {
    fs::read_dir(path)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "rs"))
        .collect()
}
