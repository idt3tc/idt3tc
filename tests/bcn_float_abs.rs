//! BC1 output must not depend on the C++ standard library CMP_Core is built
//! against. Its BC1 color encoders once called unqualified `abs()` on floats
//! to guess the principal axis. libc++ (release builds via zig) and the MSVC
//! STL resolve that to a float overload, but libstdc++ (a native build with
//! the host gcc or clang) to `int abs(int)`, so native builds and tests
//! encoded some blocks differently from the release binaries. The expected
//! bytes below are the release binaries' output.

use idt3tc::img::bcn::{BlockFormat, BlockOptions, compress_surface};

/// Parses 16 RGB pixels given as 96 hex digits into an opaque 4x4 RGBA
/// block.
fn opaque_block(hex: &str) -> Vec<u8> {
    let rgb: Vec<u8> = (0..hex.len()).step_by(2).map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap()).collect();
    assert_eq!(rgb.len(), 48);
    rgb.chunks(3).flat_map(|p| [p[0], p[1], p[2], 0xff]).collect()
}

#[test]
fn bc1_matches_release_builds() {
    // Two blocks from an upscaled noise texture on which builds against
    // libstdc++ picked different endpoints.
    let cases = [
        (
            "817fe38878e58f71e7956be9817fe38878e58f71e7956be9817fe38878e58f71e7956be9817fe38878e58f71e7956be9",
            [0x5c, 0x93, 0xfc, 0x83, 0x2d, 0x2d, 0x2d, 0x2d],
        ),
        (
            "66cd3662d1325ed52e5ad92b66cd3662d1325ed52e5ad92b66cd3662d1325ed52e5ad92b66cd3662d1325ed52e5ad92b",
            [0x67, 0x66, 0xc5, 0x5e, 0x78, 0x78, 0x78, 0x78],
        ),
    ];
    for (n, (hex, expected)) in cases.iter().enumerate() {
        let block = opaque_block(hex);
        let got = compress_surface(&block, 4, 4, BlockFormat::Bc1, &BlockOptions::default()).unwrap();
        assert_eq!(got, expected, "block {n}");
    }
}
