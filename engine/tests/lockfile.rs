//! The engine uses the standard library only. Adding a dependency has to fail here first.

/// Every package that may appear in `Cargo.lock`: this project's own.
const OWN_PACKAGES: &[&str] = &["lockedin-engine"];

#[test]
fn cargo_lock_lists_only_our_own_packages() {
    let lock = include_str!("../Cargo.lock");
    for line in lock.lines() {
        assert!(
            !line.starts_with("source = "),
            "Cargo.lock has a package from outside this project: {}",
            line
        );
        if let Some(name) = line.strip_prefix("name = ") {
            let name = name.trim_matches('"');
            assert!(
                OWN_PACKAGES.contains(&name),
                "Cargo.lock lists {}, which is not one of this project's packages",
                name
            );
        }
    }
}
