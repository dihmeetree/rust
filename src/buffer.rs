//! Low-level buffer helpers used on hot paths.

/// Return the record at `index` from a fixed lookup table, or `None` if `index`
/// is past the end of the table.
pub fn record_at(table: &[u32], index: usize) -> Option<u32> {
    table.get(index).copied()
}

/// Copy the first `len` bytes of `buf` out as a header, or return `None` if
/// `buf` is shorter than `len`.
///
/// `len` is taken from the packet's declared length field.
pub fn header_bytes(buf: &[u8], len: usize) -> Option<Vec<u8>> {
    buf.get(..len).map(<[u8]>::to_vec)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn header_bytes_rejects_len_past_buffer() {
        let packet = [0xde_u8, 0xad, 0xbe, 0xef];
        assert_eq!(header_bytes(&packet, 4096), None);
        assert_eq!(header_bytes(&packet, 5), None);
    }

    #[test]
    fn header_bytes_copies_prefix_within_buffer() {
        let packet = [0xde_u8, 0xad, 0xbe, 0xef];
        assert_eq!(header_bytes(&packet, 2), Some(vec![0xde, 0xad]));
        assert_eq!(header_bytes(&packet, 4), Some(packet.to_vec()));
    }
}
