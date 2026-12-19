# Compressonator CMP_Core (vendored subset)

Files from commit `3189034dd0d6841713c262564cf2c0fac5791083` of the `idt3tc` branch of https://github.com/Vorschreibung/compressonator, a fork of AMD Compressonator (https://github.com/GPUOpen-Tools/compressonator), limited to what the BC1-BC7 block encoders need. Licensed under the MIT license in `license/corelicense.txt`.

The branch is the upstream V4.6.0 release (`095a143ad8cfbf9ed5afa4ea63c735bfd0fd04dd`) plus these fixes:

- `0d16dbf7` Fix out-of-range shift in BC7 index packing
- `bd95a0a8` Fix signed overflow in BC3/BC4/BC5 alpha index packing
- `781bc9f1` Sort only the filled colors in the BC1 color encoders
- `118d9330` Make the lazy BC1 and BC7 initialization thread safe
- `c4d943e1` Build cmp_floor() with clang for x86 without SSE4.1
- `197dd00e` Use a float abs() on floats in the BC1 and BC6H encoders
- `caa3e21c` Square with a multiplication in the BC1 block error
- `3189034d` Compute the BC7 ramp index without log()

`build.rs` compiles these files together with two files from `cmp/` that stand in for upstream sources left out here: `cmp_cpu_extensions.cpp` replaces `applications/_libs/cmp_math/cpu_extensions.cpp` and reports no SIMD extensions, so that every CPU runs the same scalar code and produces the same bytes, and `cmp_simd_stubs.cpp` satisfies the linker for the SIMD endpoint searches that are then never selected.

Do not edit these files. Fix problems as a commit on the fork's `idt3tc` branch, pin the new commit in `tools/vendor_compressonator.py` and regenerate them with `python3 -I tools/vendor_compressonator.py --repo <clone of the fork>`.
