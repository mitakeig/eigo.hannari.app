//! `src/learning/` is pure: no framework, no database, no clock, no randomness of its own.
//! (Comments may mention these words; code may not.)

use std::fs;

#[test]
fn the_learning_module_does_not_depend_on_the_framework_database_or_clock() {
    let forbidden = [
        "laravel",
        "sqlx",
        "SystemTime",
        "Instant::now",
        "std::time",
        "rand::",
        "chrono",
        "jiff",
    ];
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/src/learning");
    let mut checked = 0;
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|e| e != "rs") {
            continue;
        }
        checked += 1;
        let source = fs::read_to_string(&path).unwrap();
        for (n, line) in source.lines().enumerate() {
            let code = line.split("//").next().unwrap_or("");
            for word in forbidden {
                assert!(
                    !code.contains(word),
                    "{}:{} uses `{word}`: {line}",
                    path.display(),
                    n + 1
                );
            }
        }
    }
    assert!(checked >= 6, "expected the learning module files, found {checked}");
}
