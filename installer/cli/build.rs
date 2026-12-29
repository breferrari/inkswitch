//! Puts every profile, a folder in `profiles/`, into the program, so that no source file names a model. The page's rules are built with it too.

use std::path::Path;
use std::{env, fs, io};

fn main() -> io::Result<()> {
    let folder = Path::new("../../profiles").canonicalize()?;
    println!("cargo::rerun-if-changed={}", folder.display());
    let mut names = Vec::new();
    for entry in fs::read_dir(&folder)? {
        let path = entry?.path();
        if path.is_dir() {
            names.push(path);
        }
    }
    names.sort();
    let mut code = String::from("[\n");
    for path in names {
        let (reader, table) = (path.join("reader.toml"), path.join("partitions.csv"));
        for file in [&reader, &table] {
            println!("cargo::rerun-if-changed={}", file.display());
        }
        let name = path.file_name().unwrap_or_default();
        code += &format!("    ({name:?}, include_str!({reader:?}), include_str!({table:?})),\n");
    }
    code += "]\n";
    let out = env::var_os("OUT_DIR").ok_or_else(|| io::Error::other("no OUT_DIR"))?;
    fs::write(Path::new(&out).join("profiles.rs"), code)
}
