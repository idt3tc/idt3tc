//! The block encoders must not depend on leftover stack contents. CMP_Core
//! once sorted uninitialized stack entries into the colors of BC3 blocks
//! with transparent pixels, so the same image compressed to different bytes
//! depending on what the worker thread had run before. Encoding repeatedly
//! after filling the stack with different patterns catches such reads
//! reliably, unlike comparing runs that merely use several threads.

use idt3tc::img::bcn::{BlockFormat, BlockOptions, compress_surface};
use std::hint::black_box;

/// Overwrites a large region of the stack below the caller with `byte`, so
/// that a call made next from the same frame finds the pattern in its
/// uninitialized locals.
#[inline(never)]
fn poison_stack(byte: u8) {
    let mut buf = [0u8; 256 * 1024];
    buf.fill(byte);
    // Keeps the writes from being optimized away.
    black_box(&mut buf);
}

/// 16 single-block 4x4 RGBA surfaces; block `n` has `n` pixels at or above
/// alpha 128 and the rest below it, with pseudo-random colors so that the
/// encoders cannot take their exact shortcuts.
fn partly_transparent_blocks() -> Vec<Vec<u8>> {
    let mut seed = 0x1234_5678u32;
    let mut next = move || {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (seed >> 24) as u8
    };
    (0..16)
        .map(|n| {
            (0..16)
                .flat_map(|pixel| {
                    let alpha = if pixel < n { 128 + next() / 2 } else { next() / 2 };
                    [next(), next(), next(), alpha]
                })
                .collect()
        })
        .collect()
}

#[test]
fn output_does_not_depend_on_stack_contents() {
    let blocks = partly_transparent_blocks();
    // One worker, so that each block is encoded on the thread whose stack
    // was just poisoned, at the same depth each time.
    let pool = rayon::ThreadPoolBuilder::new().num_threads(1).build().unwrap();
    let formats = [
        BlockFormat::Bc1,
        BlockFormat::Bc1a,
        BlockFormat::Bc2,
        BlockFormat::Bc3,
        BlockFormat::Bc4,
        BlockFormat::Bc5,
        BlockFormat::Bc7,
    ];
    for f in formats {
        // Every block is encoded on its own right after poisoning, as later
        // blocks of a surface would only see what the previous one left.
        let encode = |byte: u8| -> Vec<Vec<u8>> {
            blocks
                .iter()
                .map(|block| {
                    pool.install(|| {
                        poison_stack(byte);
                        compress_surface(block, 4, 4, f, &BlockOptions::default()).unwrap()
                    })
                })
                .collect()
        };
        // 0x00 and 0x11 sort below real colors with alpha >= 128, so that a
        // sort over uninitialized entries would pull them in.
        let reference = encode(0x00);
        for byte in [0x11, 0x7f, 0xff] {
            let other = encode(byte);
            for (n, (a, b)) in reference.iter().zip(&other).enumerate() {
                assert!(a == b, "{f:?} block {n} differs after filling the stack with {byte:#04x}");
            }
        }
    }
}
