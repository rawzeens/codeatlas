pub const CANDIDATE_EXTENSIONS: &[&str] = &[".ts", ".tsx", ".js", ".jsx", ".mjs", ".cjs"];

pub fn with_extensions(base: &str) -> Vec<String> {
    let mut out = vec![base.to_string()];
    for ext in CANDIDATE_EXTENSIONS {
        out.push(format!("{base}{ext}"));
        out.push(format!("{base}/index{ext}"));
    }
    out
}
