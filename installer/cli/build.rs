//! Puts every profile of `profiles/` into the program, so that no source file names a model.

use std::path::Path;
use std::{env, fs, io};

fn main() -> io::Result<()> {
    let folder = Path::new("../../profiles").canonicalize()?;
    println!("cargo::rerun-if-changed={}", folder.display());
    let mut names = Vec::new();
    for entry in fs::read_dir(&folder)? {
        let path = entry?.path();
        if path.extension().is_some_and(|e| e == "toml") {
            names.push(path);
        }
    }
    names.sort();
    let mut code = String::from("[\n");
    for path in names {
        // `[table_installed]` in the profile names this file, and a test holds the two together.
        let table = path.with_extension("partitions.csv");
        for file in [&path, &table] {
            println!("cargo::rerun-if-changed={}", file.display());
        }
        code += &format!("    (include_str!({path:?}), include_str!({table:?})),\n");
    }
    code += "]\n";
    let out = env::var_os("OUT_DIR").ok_or_else(|| io::Error::other("no OUT_DIR"))?;
    fs::write(Path::new(&out).join("profiles.rs"), code)
}
