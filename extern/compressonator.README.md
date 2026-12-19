# Compressonator CMP_Core (vendored subset)

Files from commit `{commit}` of the `idt3tc` branch of {fork_url}, a fork of AMD Compressonator ({upstream_url}), limited to what the BC1-BC7 block encoders need. Licensed under the MIT license in `license/corelicense.txt`.

The branch is the upstream {upstream_tag} release (`{upstream_commit}`) plus these fixes:

{fixes}

Do not edit these files. Fix problems as a commit on the fork's `idt3tc` branch, pin the new commit in `tools/vendor_compressonator.py` and regenerate them with `python3 -I tools/vendor_compressonator.py --repo <clone of the fork>`.
