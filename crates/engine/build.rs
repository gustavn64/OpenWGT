//! Builds the port's own graphics, sounds and data (`opengfx`, `opensfx`,
//! `opendata`, `openparts`, `opennet`: the folders of the same names, and
//! each language's, `opendata-sv` ...) into the program: a table of every
//! file under each, path and bytes.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

fn files(dir: &Path, base: &Path, out: &mut Vec<(String, PathBuf)>) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            files(&p, base, out);
        } else if p.file_name().is_some_and(|n| n != "README.md") {
            let rel = p.strip_prefix(base).unwrap_or(&p);
            let rel = rel
                .components()
                .map(|c| c.as_os_str().to_string_lossy().into_owned())
                .collect::<Vec<_>>()
                .join("/");
            out.push((rel, p));
        }
    }
}

/// The families of packs: each `<family>` folder is the English pack (or
/// the pictures and sounds every language shares), each `<family>-<code>`
/// folder the language `code`'s (`engine::lang`), found by its name.
const FAMILIES: [&str; 5] = ["opengfx", "opensfx", "opendata", "openparts", "opennet"];

fn main() {
    let here = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    // A new language's folder makes the table again.
    println!("cargo:rerun-if-changed={}", here.display());
    for family in FAMILIES {
        embed(family, "BUILTIN");
        let mut langs: Vec<String> = std::fs::read_dir(&here)
            .into_iter()
            .flatten()
            .flatten()
            .filter(|e| e.path().is_dir())
            .filter_map(|e| {
                let name = e.file_name().into_string().ok()?;
                let code = name.strip_prefix(family)?.strip_prefix('-')?;
                (!code.is_empty() && code.bytes().all(|b| b.is_ascii_lowercase())).then(|| code.to_owned())
            })
            .collect();
        langs.sort();
        // `<family>_langs.rs`: each language's files, by its code.
        let mut src = String::from("/// Each language's pack (`build.rs`): its code and its files.\nconst BUILTIN_LANGS: &[(&str, &[(&str, &[u8])])] = &[\n");
        for code in &langs {
            let _ = writeln!(src, "({code:?}, {}),", table(&format!("{family}-{code}")));
        }
        src.push_str("];\n");
        let out = Path::new(&std::env::var("OUT_DIR").unwrap()).join(format!("{family}_langs.rs"));
        std::fs::write(out, src).unwrap();
    }
}

/// Writes `$OUT_DIR/<pack>_files.rs`: the constant `name`, the files of
/// folder `pack` (none if there's no such folder).
fn embed(pack: &str, name: &str) {
    let src = format!("/// The pack's files (`build.rs`).\nconst {name}: &[(&str, &[u8])] = {};\n", table(pack));
    let out = Path::new(&std::env::var("OUT_DIR").unwrap()).join(format!("{pack}_files.rs"));
    std::fs::write(out, src).unwrap();
}

/// The files of folder `pack`, path and bytes, as a Rust slice.
fn table(pack: &str) -> String {
    let dir = Path::new(&std::env::var("CARGO_MANIFEST_DIR").unwrap()).join(pack);
    // A folder: Cargo looks at everything in it.
    println!("cargo:rerun-if-changed={}", dir.display());
    let mut found = Vec::new();
    files(&dir, &dir, &mut found);
    found.sort();
    let mut src = String::from("&[\n");
    for (rel, path) in &found {
        let _ = writeln!(src, "    ({rel:?}, include_bytes!({:?})),", path.display().to_string());
    }
    src.push(']');
    src
}
