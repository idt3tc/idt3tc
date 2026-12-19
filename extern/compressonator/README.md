# Compressonator CMP_Core (vendored subset)

Files from commit `bd95a0a8aaf56b5d9a88df171c7a5f761af41d51` of the `idt3tc` branch of https://github.com/Vorschreibung/compressonator, a fork of AMD Compressonator (https://github.com/GPUOpen-Tools/compressonator), limited to what the BC1-BC7 block encoders need. Licensed under the MIT license in `license/corelicense.txt`.

The branch is the upstream V4.6.0 release (`095a143ad8cfbf9ed5afa4ea63c735bfd0fd04dd`) plus these fixes:

- `0d16dbf7` Fix out-of-range shift in BC7 index packing
- `bd95a0a8` Fix signed overflow in BC3/BC4/BC5 alpha index packing

Do not edit these files. Fix problems as a commit on the fork's `idt3tc` branch, pin the new commit in `tools/vendor_compressonator.py` and regenerate them with `python3 -I tools/vendor_compressonator.py --repo <clone of the fork>`.
