//! Fails if an HTTP client crate is added as a *direct* dependency.
//! Tauri may pull `reqwest` transitively; CodeAtlas must not depend on it itself.

const FORBIDDEN: &[&str] = &[
    "reqwest", "ureq", "surf", "isahc", "attohttpc", "minreq", "ehttp",
];

#[test]
fn cargo_toml_has_no_direct_http_client_crates() {
    let manifest = include_str!("../Cargo.toml");
    let mut in_dependencies = false;
    let mut offenders = Vec::new();

    for line in manifest.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') {
            in_dependencies = trimmed == "[dependencies]"
                || trimmed == "[build-dependencies]"
                || trimmed == "[dev-dependencies]";
            continue;
        }
        if !in_dependencies || trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        for crate_name in FORBIDDEN {
            if trimmed.starts_with(&format!("{crate_name} "))
                || trimmed.starts_with(&format!("{crate_name}="))
            {
                offenders.push(*crate_name);
            }
        }
    }

    assert!(
        offenders.is_empty(),
        "Direct HTTP client dependencies are not allowed. Found: {offenders:?}"
    );
}
