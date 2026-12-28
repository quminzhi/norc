//! Combine reference implementations with shared cases, never with learner code.
use std::{collections::BTreeSet, env, fs, io, path::PathBuf};

fn harness(key: &str) -> String {
    format!(
        r#"include!(concat!(env!("CARGO_MANIFEST_DIR"), "/solutions/{key}.rs"));
           include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/cases/{key}.rs"));
"#
    )
}

fn valid_key(key: &str) -> bool {
    key.len() == 5 && key.starts_with('p') && key[1..].bytes().all(|b| b.is_ascii_digit())
}

fn main() -> io::Result<()> {
    println!("cargo:rerun-if-changed=tools/build.rs");
    if env::var_os("CARGO_FEATURE_REFERENCE").is_none() {
        return Ok(());
    }

    // A single reference uses unqualified test names, like the practice target.
    // The full suite always includes every solution, even with an inherited selector.
    let output = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("exercises.rs");
    if env::var_os("CARGO_FEATURE_AGGREGATE").is_none() {
        println!("cargo:rerun-if-env-changed=NORC_REFERENCE");
        if let Ok(key) = env::var("NORC_REFERENCE") {
            assert!(valid_key(&key), "Expected a problem name such as p0001");
            return fs::write(output, harness(&key));
        }
    }

    // Discover both sides so a missing counterpart fails to compile.
    let mut keys = BTreeSet::new();
    for folder in ["solutions", "tests/cases"] {
        println!("cargo:rerun-if-changed={folder}");
        for entry in fs::read_dir(folder)? {
            let path = entry?.path();
            if let Some(key) = path.file_stem().and_then(|s| s.to_str()) {
                if path.extension().is_some_and(|ext| ext == "rs") && valid_key(key) {
                    keys.insert(key.to_owned());
                }
            }
        }
    }
    assert!(!keys.is_empty(), "No solutions found");
    let modules: String = keys
        .iter()
        .map(|key| format!("mod {key} {{\n{}}}\n", harness(key)))
        .collect();
    fs::write(output, modules)
}
