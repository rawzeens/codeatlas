//! Binary file heuristics for the scanner.

pub fn contains_nul_byte(bytes: &[u8]) -> bool {
    bytes.iter().take(8000).any(|byte| *byte == 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_nul() {
        assert!(contains_nul_byte(&[1, 2, 0, 3]));
        assert!(!contains_nul_byte(b"export const x = 1;"));
    }
}
