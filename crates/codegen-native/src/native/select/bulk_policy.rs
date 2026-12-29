pub fn direct_copy(bytes: u64, align: u64, wide: bool) -> bool {
    bytes <= 32 || (bytes <= 64 && align >= 8) || (wide && bytes <= 256)
}

// A fixed copy too long for straight moves and shorter than this runs as a
// loop of 64-byte steps through the bulk register. REP MOVSB starts in
// microcode, which a block of a few hundred bytes never earns back; from
// about three kilobytes the string instruction is level with the loop and
// past four it is ahead.
pub const kLoopCopyBytes: u64 = 3072;

// Where the C library is there to be called, every fixed copy of this size or
// more is a call of its copy instead. The library moves 32 or 64 bytes at a
// time where the machine can (and tunes ERMS/AVX2/AVX-512 for larger sizes);
// the inline loop is level with it at a quarter of a kilobyte and slower above
// half a kilobyte, while raw REP MOVSB trails the library at 3 KiB and above.
pub const kLibraryCopyBytes: u64 = 512;

pub fn loop_copy(bytes: u64, align: u64, wide: bool) -> bool {
    wide && !direct_copy(bytes, align, wide) && bytes < kLoopCopyBytes
}

pub fn always_direct_zero(bytes: u64, wide: bool) -> bool {
    bytes == 1 || bytes == 2 || bytes == 4 || bytes == 8 || bytes == 16 || (wide && bytes <= 256)
}
