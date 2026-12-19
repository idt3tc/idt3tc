#!/usr/bin/env bash
# Bump the project version by one minor step (X.Y.Z -> X.(Y+1).0) and commit
# the result.
#
# The version lives in the [package] table of Cargo.toml (the one dev.py and
# the CI release use) and in the [workspace] table of pixi.toml, which is kept
# in sync. Cargo.lock records the package version too and builds run with
# --locked, so its idt3tc entry is updated as well, without touching any of
# the dependency pins.
set -euo pipefail

cd "$(dirname "$(readlink -f "$0")")"

files=(Cargo.toml pixi.toml Cargo.lock)

# Only the version bump may end up in the commit, so refuse to run on top of
# uncommitted changes to the files it edits.
if ! git diff --quiet HEAD -- "${files[@]}"; then
    echo "bump.sh: uncommitted changes in ${files[*]}, commit or stash them first" >&2
    exit 1
fi

# Print the value of the `version = "..."` key inside the given TOML table.
read_version() {
    local file=$1 table=$2
    awk -v table="[$table]" '
        /^\[/ { in_table = ($0 == table) }
        in_table && /^version[ \t]*=/ {
            match($0, /"[^"]*"/)
            print substr($0, RSTART + 1, RLENGTH - 2)
            exit
        }
    ' "$file"
}

# Replace the value of the `version = "..."` key inside the given TOML table,
# leaving every other line, including version keys of other tables, alone.
write_version() {
    local file=$1 table=$2 version=$3 tmp
    tmp=$(mktemp "$file.XXXXXX")
    awk -v table="[$table]" -v version="$version" '
        /^\[/ { in_table = ($0 == table) }
        in_table && !done && /^version[ \t]*=/ {
            sub(/"[^"]*"/, "\"" version "\"")
            done = 1
        }
        { print }
    ' "$file" > "$tmp"
    mv "$tmp" "$file"
}

old=$(read_version Cargo.toml package)
if [[ ! $old =~ ^([0-9]+)\.([0-9]+)\.([0-9]+)$ ]]; then
    echo "bump.sh: version \"$old\" in Cargo.toml is not of the form X.Y.Z" >&2
    exit 1
fi
new="${BASH_REMATCH[1]}.$((BASH_REMATCH[2] + 1)).0"

# The two files are expected to agree; if they do not, something went wrong
# earlier and should be looked at instead of silently overwritten.
pixi_old=$(read_version pixi.toml workspace)
if [[ $pixi_old != "$old" ]]; then
    echo "bump.sh: pixi.toml has version \"$pixi_old\", Cargo.toml has \"$old\"" >&2
    exit 1
fi

write_version Cargo.toml package "$new"
write_version pixi.toml workspace "$new"

# Rewrite only the idt3tc entry of Cargo.lock; --offline keeps cargo from
# looking for newer dependency versions.
cargo update --offline --package idt3tc

# Make sure the edits landed and Cargo.lock agrees with Cargo.toml, which is
# what the --locked builds require.
for check in "Cargo.toml package" "pixi.toml workspace"; do
    read -r file table <<< "$check"
    if [[ $(read_version "$file" "$table") != "$new" ]]; then
        echo "bump.sh: failed to update the version in $file" >&2
        exit 1
    fi
done
cargo metadata --locked --offline --format-version 1 > /dev/null

git commit --quiet -m "Bump version to $new" -- "${files[@]}"
echo "bumped version from $old to $new"
