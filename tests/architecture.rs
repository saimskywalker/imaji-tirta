//! Checks on the shape of `src/`, not on the arithmetic.
//!
//! The library is layered, lowest first. A file may use `crate::` paths from
//! its own layer and the layers before it, never from a later one. All of it
//! is pure calculation: no file, network, process or environment access, no
//! printing, no panicking shortcuts, and no dependencies.

use std::fs;
use std::path::{Path, PathBuf};

/// The layer folders under `src/`, lowest first.
const LAYERS: &[&str] = &["foundation", "canal", "planning", "works", "report"];

/// The layer each public module and root item belongs to. Constants declared
/// in `lib.rs`, such as `GRAVITY`, may be used from any layer.
const OWNERS: &[(&str, &str)] = &[
    ("foundation", "foundation"),
    ("check", "foundation"),
    ("error", "foundation"),
    ("units", "foundation"),
    ("KpError", "foundation"),
    ("Result", "foundation"),
    ("canal", "canal"),
    ("section", "canal"),
    ("uniform_flow", "canal"),
    ("freeboard", "canal"),
    ("design", "canal"),
    ("planning", "planning"),
    ("water", "planning"),
    ("tertiary", "planning"),
    ("works", "works"),
    ("structures", "works"),
    ("conduit", "works"),
    ("report", "report"),
];

fn src_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            src_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

/// Every `.rs` file under `src/`, as (path relative to `src/`, code lines).
/// Comment and doc comment lines are dropped, so examples in docs do not count.
fn sources() -> Vec<(String, Vec<String>)> {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    src_files(&src, &mut files);
    files.sort();
    files
        .into_iter()
        .map(|path| {
            let relative = path
                .strip_prefix(&src)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            let code = fs::read_to_string(&path)
                .unwrap()
                .lines()
                .filter(|line| !line.trim_start().starts_with("//"))
                .map(str::to_owned)
                .collect();
            (relative, code)
        })
        .collect()
}

fn layer_of(relative: &str) -> Option<&'static str> {
    let folder = relative.split('/').next()?;
    LAYERS.iter().copied().find(|layer| *layer == folder)
}

fn rank(layer: &str) -> usize {
    LAYERS.iter().position(|l| *l == layer).unwrap()
}

/// The first path segment of every `crate::` path in a line.
fn crate_paths(line: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut rest = line;
    while let Some(at) = rest.find("crate::") {
        rest = &rest[at + "crate::".len()..];
        if let Some(group) = rest.strip_prefix('{') {
            let end = group.find('}').unwrap_or(group.len());
            for item in group[..end].split(',') {
                let head = item.trim().split("::").next().unwrap_or("");
                if !head.is_empty() {
                    found.push(head.to_owned());
                }
            }
        } else {
            let head: String = rest
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect();
            found.push(head);
        }
    }
    found
}

#[test]
fn every_source_file_is_lib_rs_or_in_a_known_layer() {
    let strays: Vec<String> = sources()
        .into_iter()
        .map(|(file, _)| file)
        .filter(|file| file != "lib.rs" && layer_of(file).is_none())
        .collect();
    assert!(strays.is_empty(), "files outside the layers: {strays:?}");
}

/// Names of the `pub const` items declared in `lib.rs`.
fn root_constants(sources: &[(String, Vec<String>)]) -> Vec<String> {
    sources
        .iter()
        .filter(|(file, _)| file == "lib.rs")
        .flat_map(|(_, code)| code.iter())
        .filter_map(|line| line.trim().strip_prefix("pub const "))
        .map(|rest| rest.split(':').next().unwrap_or("").trim().to_owned())
        .collect()
}

#[test]
fn layers_only_use_their_own_layer_and_the_layers_before_it() {
    let sources = sources();
    let constants = root_constants(&sources);
    assert!(constants.iter().any(|c| c == "GRAVITY"), "{constants:?}");
    let mut violations = Vec::new();
    for (file, code) in sources {
        let Some(from) = layer_of(&file) else {
            continue;
        };
        for line in &code {
            for head in crate_paths(line) {
                if constants.contains(&head) {
                    continue;
                }
                match OWNERS.iter().find(|(name, _)| *name == head) {
                    Some((_, to)) if rank(to) > rank(from) => {
                        violations.push(format!("{file} ({from}) uses crate::{head} ({to})"));
                    }
                    Some(_) => {}
                    None => violations.push(format!(
                        "{file} uses crate::{head}, which is not in OWNERS in tests/architecture.rs"
                    )),
                }
            }
        }
    }
    assert!(violations.is_empty(), "{violations:#?}");
}

#[test]
fn the_library_does_no_io_and_has_no_panicking_shortcuts() {
    const BANNED: &[&str] = &[
        "std::fs",
        "std::net",
        "std::io",
        "std::process",
        "std::env",
        "std::thread",
        "unsafe",
        "extern crate",
        "print!(",
        "println!(",
        "eprint!(",
        "eprintln!(",
        "dbg!(",
        "env!(",
        "include_bytes!(",
        ".unwrap()",
        ".expect(",
        "panic!(",
        "unreachable!(",
        "todo!(",
        "unimplemented!(",
    ];
    let mut hits = Vec::new();
    for (file, code) in sources() {
        for line in &code {
            for banned in BANNED {
                if line.contains(banned) {
                    hits.push(format!("{file}: {}", line.trim()));
                }
            }
        }
    }
    assert!(hits.is_empty(), "{hits:#?}");
}

#[test]
fn only_the_report_layer_writes_multi_line_reports() {
    let hits: Vec<String> = sources()
        .into_iter()
        .filter(|(file, code)| {
            layer_of(file) != Some("report") && code.iter().any(|l| l.contains("writeln!"))
        })
        .map(|(file, _)| file)
        .collect();
    assert!(
        hits.is_empty(),
        "move these Display impls to src/report/: {hits:?}"
    );
}

#[test]
fn mm_per_day_becomes_litres_per_second_per_hectare_in_one_place() {
    let hits: Vec<String> = sources()
        .into_iter()
        .filter(|(_, code)| code.iter().any(|l| l.contains("8.64")))
        .map(|(file, _)| file)
        .collect();
    assert_eq!(hits, ["foundation/units.rs"]);
}

#[test]
fn the_crate_has_no_dependencies() {
    let manifest =
        fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml")).unwrap();
    let sections: Vec<&str> = manifest
        .lines()
        .map(str::trim)
        .filter(|line| line.starts_with('[') && line.contains("dependencies"))
        .collect();
    assert!(sections.is_empty(), "{sections:?}");
}
