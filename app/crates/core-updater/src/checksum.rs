//! `CHECKSUMS.txt` handling and SHA-256 verification (§3.5.4).
//!
//! Format: one `<sha256-hex>  <filename>` pair per line (sha256sum style).
//! The golden rule lives in [`verify_file`]: any failure **deletes the
//! downloaded file** and errors — nothing is ever installed unverified.

use std::collections::HashMap;
use std::fs;
use std::io::Read;
use std::path::Path;

use sha2::{Digest, Sha256};

use crate::error::UpdateError;

/// filename (lowercase basename) → lowercase hex digest.
pub type Checksums = HashMap<String, String>;

/// Parse `CHECKSUMS.txt` content. Blank lines and `#` comments are skipped;
/// entries without a 64-hex-digest field are dropped (never trusted).
pub fn parse_checksums(text: &str) -> Checksums {
    let mut out = Checksums::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut fields = line.split_whitespace();
        let (Some(digest), Some(file)) = (fields.next(), fields.next()) else {
            continue;
        };
        // sha256sum binary-mode lines prefix the name with `*`.
        let file = file.strip_prefix('*').unwrap_or(file);
        if digest.len() != 64 || !digest.bytes().all(|b| b.is_ascii_hexdigit()) {
            continue;
        }
        let key = Path::new(file)
            .file_name()
            .map(|f| f.to_string_lossy().to_lowercase())
            .unwrap_or_else(|| file.to_lowercase());
        out.insert(key, digest.to_ascii_lowercase());
    }
    out
}

/// Streaming SHA-256 of a file, lowercase hex.
pub fn sha256_file(path: &Path) -> Result<String, UpdateError> {
    let mut file = fs::File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; 64 * 1024];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(hasher
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect())
}

/// Verify `path` against `checksums`. On any failure (missing entry or
/// mismatch) the file is **deleted** and an error returned — the caller must
/// not proceed to install (§3.5.4).
pub fn verify_file(path: &Path, checksums: &Checksums) -> Result<(), UpdateError> {
    let name = path
        .file_name()
        .map(|f| f.to_string_lossy().to_lowercase())
        .unwrap_or_default();

    let Some(expected) = checksums.get(&name) else {
        let _ = fs::remove_file(path);
        return Err(UpdateError::ChecksumMissing(name));
    };
    let actual = sha256_file(path)?;
    if !constant_time_eq_hex(expected, &actual) {
        let _ = fs::remove_file(path);
        return Err(UpdateError::ChecksumMismatch {
            file: name,
            expected: expected.clone(),
            actual,
        });
    }
    Ok(())
}

/// Compare two hex digests without short-circuiting on the first difference.
fn constant_time_eq_hex(a: &str, b: &str) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.bytes().zip(b.bytes()) {
        diff |= x ^ y;
    }
    diff == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_file(tag: &str, content: &[u8]) -> std::path::PathBuf {
        static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let n = SEQ.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let dir =
            std::env::temp_dir().join(format!("w11tr-verify-{tag}-{}-{n}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("win11-taskbar-redesign-portable.exe");
        fs::write(&path, content).unwrap();
        path
    }

    const HELLO_SHA256: &str = "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824"; // sha256("hello")

    #[test]
    fn parses_sha256sum_style_lines() {
        let text = "\
# published by the release pipeline
2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824  win11-taskbar-redesign-portable.exe
2CF24DBA5FB0A30E26E83B2AC5B9E29E1B161E5C1FA7425E73043362938B9824 *sub/dir/setup.exe

not-a-digest  garbage.exe
short  broken.exe
";
        let cs = parse_checksums(text);
        assert_eq!(cs.len(), 2, "invalid digests dropped");
        assert_eq!(
            cs.get("win11-taskbar-redesign-portable.exe").unwrap(),
            HELLO_SHA256
        );
        assert_eq!(
            cs.get("setup.exe").unwrap(),
            HELLO_SHA256,
            "digest lowercased, name reduced to basename"
        );
    }

    #[test]
    fn sha256_file_matches_known_digest() {
        let path = temp_file("hash", b"hello");
        assert_eq!(sha256_file(&path).unwrap(), HELLO_SHA256);
        fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[test]
    fn verify_match_keeps_file() {
        let path = temp_file("match", b"hello");
        let mut cs = Checksums::new();
        cs.insert(
            "win11-taskbar-redesign-portable.exe".into(),
            HELLO_SHA256.into(),
        );
        verify_file(&path, &cs).unwrap();
        assert!(path.exists());
        fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[test]
    fn verify_mismatch_deletes_file_and_errors() {
        let path = temp_file("mismatch", b"hello");
        let mut cs = Checksums::new();
        cs.insert("win11-taskbar-redesign-portable.exe".into(), "0".repeat(64));
        let err = verify_file(&path, &cs).unwrap_err();
        assert!(
            matches!(err, UpdateError::ChecksumMismatch { .. }),
            "unexpected: {err}"
        );
        assert!(!path.exists(), "tampered file must be deleted");
        fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[test]
    fn verify_missing_entry_deletes_file_and_errors() {
        let path = temp_file("noentry", b"hello");
        let err = verify_file(&path, &Checksums::new()).unwrap_err();
        assert!(
            matches!(err, UpdateError::ChecksumMissing(_)),
            "unexpected: {err}"
        );
        assert!(!path.exists(), "unverifiable file must be deleted");
        fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }
}
