#!/usr/bin/env bash
set -euo pipefail

# Bump version in Cargo.toml, Cargo.lock and the VERSION file
NEW_VERSION="${1:?Usage: $0 <new-version>}"

# CalVer YYYY.M.D without leading zeros, which is also a valid semantic version, with a
# suffix like -rc1 or -2
if ! [[ "$NEW_VERSION" =~ ^20[0-9]{2}\.([1-9]|1[0-2])\.([1-9]|[12][0-9]|3[01])(-([1-9][0-9]*|[a-z]+[0-9]*))?$ ]]; then
    echo "error: '$NEW_VERSION' is not a version like 2026.3.22" >&2
    exit 1
fi

# Not to follow a CDPATH into another project
CDPATH='' cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.."

sed -i "s/^version = \".*\"/version = \"$NEW_VERSION\"/" Cargo.toml
# The package's own entry; without cargo, which would need the index of its registry
sed -i "/^name = \"abacus\"\$/{n;s/^version = \".*\"/version = \"$NEW_VERSION\"/}" Cargo.lock
echo "$NEW_VERSION" > VERSION

echo "Bumped to $NEW_VERSION"
