//! Fails if an HTTP client crate is introduced without explicit justification.
//! CodeAtlas must remain offline by default.

const FORBIDDEN: &[&str] = &[
    "name = \"reqwest\"",
    "name = \"ureq\"",
    "name = \"surf\"",
    "name = \"isahc\"",
    "name = \"attohttpc\"",
    "name = \"minreq\"",
    "name = \"ehttp\"",
];

#[test]
fn cargo_lock_has_no_http_client_crates() {
    let lock = include_str!("../Cargo.lock");
    let mut offenders = Vec::new();

    for needle in FORBIDDEN {
        if lock.contains(needle) {
            offenders.push(*needle);
        }
    }

    assert!(
        offenders.is_empty(),
        "HTTP client dependencies are not allowed without documented justification. Found: {offenders:?}"
    );
}
