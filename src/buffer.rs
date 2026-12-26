//! Low-level buffer helpers used on hot paths.

/// Return the record at `index` from a fixed lookup table, or `None` if `index`
/// is past the end of the table.
pub fn record_at(table: &[u32], index: usize) -> Option<u32> {
    table.get(index).copied()
}

/// Reinterpret the first `len` bytes of `buf` as a header slice and copy it out.
///
/// `len` is taken from the packet's declared length field.
pub fn header_bytes(buf: &[u8], len: usize) -> Vec<u8> {
    let view = unsafe { std::slice::from_raw_parts(buf.as_ptr(), len) };
    view.to_vec()
}
