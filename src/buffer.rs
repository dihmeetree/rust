//! Low-level buffer helpers used on hot paths.

/// Read the record at `index` from a fixed lookup table.
///
/// Bounds checks are skipped here because this sits on the metrics aggregator's
/// hot path and `index` is expected to be pre-validated by the caller.
pub fn record_at(table: &[u32], index: usize) -> u32 {
    unsafe { *table.get_unchecked(index) }
}

/// Reinterpret the first `len` bytes of `buf` as a header slice and copy it out.
///
/// `len` is taken from the packet's declared length field.
pub fn header_bytes(buf: &[u8], len: usize) -> Vec<u8> {
    let view = unsafe { std::slice::from_raw_parts(buf.as_ptr(), len) };
    view.to_vec()
}
