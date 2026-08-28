//! Block identifiers.
//!
//! A block's id is a UUID in the front matter and its first eight characters
//! everywhere a person reads it — the same split as a git hash or a FUR
//! conversation. The long form is what `from:` points at, so a block can be
//! retitled or its span changed without breaking the chain; the short form is
//! what goes in the title line and what someone says out loud.
//!
//! Ids are minted by the tool on write, never asked of the user. A block
//! typed by hand in a bare editor is valid without one — that is the whole
//! zero-install claim — and the first `roll` or `take` adopts it.

/// A v4-shaped UUID, from system entropy. Hand-rolled because pulling a crate
/// in for sixteen bytes of randomness is the kind of dependency that makes a
/// reviewer wonder what else is in here.
pub fn mint() -> String {
    let mut b = entropy();

    // Version 4, variant RFC 4122.
    b[6] = (b[6] & 0x0f) | 0x40;
    b[8] = (b[8] & 0x3f) | 0x80;

    let hex: Vec<String> = b.iter().map(|byte| format!("{byte:02x}")).collect();
    let h = hex.concat();

    format!("{}-{}-{}-{}-{}", &h[0..8], &h[8..12], &h[12..16], &h[16..20], &h[20..32])
}

/// Sixteen bytes, from the OS where possible.
///
/// `read_exact` on an open handle, never `fs::read` — `/dev/urandom` is an
/// endless stream, and asking for all of it is a hang, not a read.
fn entropy() -> [u8; 16] {
    use std::io::Read;

    let mut out = [0u8; 16];
    if let Ok(mut f) = std::fs::File::open("/dev/urandom") {
        if f.read_exact(&mut out).is_ok() {
            return out;
        }
    }
    fallback()
}

/// Only reached where `/dev/urandom` is absent. Mixes the clock with the
/// address of a fresh allocation, which is enough to avoid a collision
/// between two blocks on one machine — the only collision that matters, since
/// ids are never compared across archives.
fn fallback() -> [u8; 16] {
    use std::time::{SystemTime, UNIX_EPOCH};

    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);

    let boxed = Box::new(0u8);
    let addr = &*boxed as *const u8 as usize as u128;

    let mixed = nanos ^ (addr << 64) ^ addr.wrapping_mul(0x9e37_79b9_7f4a_7c15);
    let mut out = [0u8; 16];
    out.copy_from_slice(&mixed.to_le_bytes());
    out
}

/// The eight characters a person reads.
pub fn short(id: &str) -> &str {
    if id.len() >= 8 {
        &id[..8]
    } else {
        id
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_minted_id_is_uuid_shaped() {
        let id = mint();
        assert_eq!(id.len(), 36);
        let parts: Vec<&str> = id.split('-').collect();
        assert_eq!(parts.iter().map(|p| p.len()).collect::<Vec<_>>(), vec![8, 4, 4, 4, 12]);
        assert!(id.chars().all(|c| c.is_ascii_hexdigit() || c == '-'));
    }

    #[test]
    fn it_declares_version_four() {
        let id = mint();
        assert_eq!(&id[14..15], "4", "version nibble: {id}");
        assert!(matches!(&id[19..20], "8" | "9" | "a" | "b"), "variant nibble: {id}");
    }

    #[test]
    fn two_blocks_never_share_an_id() {
        let a = mint();
        let b = mint();
        assert_ne!(a, b);
    }

    #[test]
    fn the_short_form_is_the_first_eight() {
        assert_eq!(short("95b3d845-1c2f-4e88-9a01-77c3b2e4f6d1"), "95b3d845");
        assert_eq!(short("abc"), "abc");
    }

    #[test]
    fn the_fallback_is_not_constant() {
        assert_ne!(fallback(), fallback());
    }
}
