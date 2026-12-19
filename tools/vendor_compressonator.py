#!/usr/bin/env python3
"""Re-creates extern/compressonator from the pinned commit of the fork.

Only the files that the CMP_Core BC1-BC7 encoders need are vendored, byte for
byte as committed on the `idt3tc` branch of the Compressonator fork. That
branch is the upstream V4.6.0 release plus local fixes (mostly for undefined
behaviour), one commit each, so every difference to upstream is reviewable
there and can be offered upstream. Run it with a clone of the fork that
contains the pinned commit:

    python3 -I tools/vendor_compressonator.py --repo ~/workspace/compressonator

The script fails if the pinned commit is missing from the clone, does not
descend from the upstream release, or lacks any expected file. Blobs are read
by their commit, so the state of the clone's working tree does not matter.
"""

import argparse
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

FORK_URL = "https://github.com/Vorschreibung/compressonator"
UPSTREAM_URL = "https://github.com/GPUOpen-Tools/compressonator"
UPSTREAM_TAG = "V4.6.0"
UPSTREAM_COMMIT = "095a143ad8cfbf9ed5afa4ea63c735bfd0fd04dd"
# Tip of the fork's idt3tc branch that is vendored.
COMMIT = "3189034dd0d6841713c262564cf2c0fac5791083"

# Include closure of the sources compiled by build.rs, plus the license that
# covers them. Keep this list explicit so upstream changes cannot slip in.
FILES = [
    "license/corelicense.txt",
    "applications/_libs/cmp_math/cmp_math_common.cpp",
    "applications/_libs/cmp_math/cmp_math_common.h",
    "applications/_libs/cmp_math/cpu_extensions.h",
    "cmp_core/shaders/bc1_cmp.h",
    "cmp_core/shaders/bc1_common_kernel.h",
    "cmp_core/shaders/bc1_encode_kernel.cpp",
    "cmp_core/shaders/bc1_encode_kernel.h",
    "cmp_core/shaders/bc2_encode_kernel.cpp",
    "cmp_core/shaders/bc2_encode_kernel.h",
    "cmp_core/shaders/bc3_encode_kernel.cpp",
    "cmp_core/shaders/bc3_encode_kernel.h",
    "cmp_core/shaders/bc4_encode_kernel.cpp",
    "cmp_core/shaders/bc4_encode_kernel.h",
    "cmp_core/shaders/bc5_encode_kernel.cpp",
    "cmp_core/shaders/bc5_encode_kernel.h",
    "cmp_core/shaders/bc6_common_encoder.h",
    "cmp_core/shaders/bc6_encode_kernel.cpp",
    "cmp_core/shaders/bc6_encode_kernel.h",
    "cmp_core/shaders/bc7_cmpmsc.h",
    "cmp_core/shaders/bc7_common_encoder.h",
    "cmp_core/shaders/bc7_encode_kernel.cpp",
    "cmp_core/shaders/bc7_encode_kernel.h",
    "cmp_core/shaders/bcn_common_api.h",
    "cmp_core/shaders/bcn_common_kernel.h",
    "cmp_core/shaders/common_def.h",
    "cmp_core/source/cmp_core.cpp",
    "cmp_core/source/cmp_core.h",
    "cmp_core/source/cmp_math_func.h",
    "cmp_core/source/cmp_math_vec4.h",
    "cmp_core/source/core_simd.h",
]

# Written as README.md next to the vendored files.
README = """\
# Compressonator CMP_Core (vendored subset)

Files from commit `{commit}` of the `idt3tc` branch of {fork_url}, a fork of AMD Compressonator ({upstream_url}), limited to what the BC1-BC7 block encoders need. Licensed under the MIT license in `license/corelicense.txt`.

The branch is the upstream {upstream_tag} release (`{upstream_commit}`) plus these fixes:

{fixes}

`build.rs` compiles these files together with two files from `cmp/` that stand in for upstream sources left out here: `cmp_cpu_extensions.cpp` replaces `applications/_libs/cmp_math/cpu_extensions.cpp` and reports no SIMD extensions, so that every CPU runs the same scalar code and produces the same bytes, and `cmp_simd_stubs.cpp` satisfies the linker for the SIMD endpoint searches that are then never selected.

Do not edit these files. Fix problems as a commit on the fork's `idt3tc` branch, pin the new commit in `tools/vendor_compressonator.py` and regenerate them with `python3 -I tools/vendor_compressonator.py --repo <clone of the fork>`.
"""


def git(repo, *args):
    """Runs git in `repo` and returns its raw stdout, exiting on failure."""
    proc = subprocess.run(["git", "-C", str(repo), *args], capture_output=True)
    if proc.returncode != 0:
        sys.exit(f"git {' '.join(args)} failed: {proc.stderr.decode(errors='replace').strip()}")
    return proc.stdout


def main():
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--repo", required=True, type=Path, help=f"clone of {FORK_URL} containing the pinned commit")
    args = ap.parse_args()

    root = Path(__file__).resolve().parent.parent
    dest = root / "extern" / "compressonator"

    commit = git(args.repo, "rev-parse", "--verify", "--end-of-options", f"{COMMIT}^{{commit}}").decode().strip()
    # The fixes must sit on top of the upstream release, so that the commits
    # listed in the README are the complete difference to upstream.
    proc = subprocess.run(["git", "-C", str(args.repo), "merge-base", "--is-ancestor", UPSTREAM_COMMIT, commit])
    if proc.returncode != 0:
        sys.exit(f"{commit} does not descend from upstream {UPSTREAM_TAG} ({UPSTREAM_COMMIT})")
    fixes = git(args.repo, "log", "--reverse", "--format=- `%h` %s", f"{UPSTREAM_COMMIT}..{commit}").decode()

    with tempfile.TemporaryDirectory() as tmp:
        staging = Path(tmp) / "compressonator"
        for name in FILES:
            # cat-file reads the blob as committed, without any filters.
            data = git(args.repo, "cat-file", "blob", f"{commit}:{name}")
            out = staging / name
            out.parent.mkdir(parents=True, exist_ok=True)
            out.write_bytes(data)
        readme = README.format(
            fork_url=FORK_URL,
            commit=commit,
            upstream_url=UPSTREAM_URL,
            upstream_tag=UPSTREAM_TAG,
            upstream_commit=UPSTREAM_COMMIT,
            fixes=fixes.strip() or "(none)",
        )
        (staging / "README.md").write_text(readme)
        if dest.exists():
            shutil.rmtree(dest)
        shutil.copytree(staging, dest)
    print(f"vendored {len(FILES)} files of {commit} into {dest}")


if __name__ == "__main__":
    main()
