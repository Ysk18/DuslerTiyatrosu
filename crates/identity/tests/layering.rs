//! The layer rule of `CLAUDE.md`: SQL lives in a store (`store/`, or a sub-area's `store.rs`
//! such as `verification/store.rs`) and the test helpers, nowhere else.

use std::{fs, path::Path};

fn rust_files(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            out.push(path);
        }
    }
}

#[test]
fn sql_lives_only_in_store() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    rust_files(&src, &mut files);
    let offenders: Vec<_> = files
        .iter()
        .filter(|path| {
            let relative = path.strip_prefix(&src).unwrap();
            let in_store = relative.starts_with("store")
                || relative.file_stem().is_some_and(|stem| stem == "store");
            !in_store && relative != Path::new("testing.rs")
        })
        .filter(|path| {
            let source = fs::read_to_string(path).unwrap();
            [
                "sqlx::query",
                "query(",
                "query_as",
                "query_scalar",
                "QueryBuilder",
                "raw_sql",
            ]
            .iter()
            .any(|needle| source.contains(needle))
        })
        .map(|path| path.strip_prefix(&src).unwrap().display().to_string())
        .collect();
    assert!(offenders.is_empty(), "SQL outside store/: {offenders:?}");
}
