//! `randomBytes(n)` from the operating system's generator.
//!
//! The crate has no direct random-byte dependency; UUIDv4 draws from the OS generator, and its 14
//! bytes outside the version and variant fields are uniform.

/// `crypto.randomBytes(n)`.
pub fn random_bytes(n: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(n + 14);
    while out.len() < n {
        let bytes = uuid::Uuid::new_v4().into_bytes();
        // Byte 6 carries the version nibble and byte 8 the variant bits.
        out.extend(
            bytes
                .iter()
                .enumerate()
                .filter(|(i, _)| *i != 6 && *i != 8)
                .map(|(_, b)| *b),
        );
    }
    out.truncate(n);
    out
}
