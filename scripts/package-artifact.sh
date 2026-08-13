#!/bin/sh

set -eu

if [ "$#" -ne 1 ]; then
    echo "usage: $0 <target>" >&2
    exit 2
fi

target=$1
case "$target" in
    '' | *[!A-Za-z0-9._-]*)
        echo "target must contain only letters, digits, dots, underscores, and hyphens" >&2
        exit 2
        ;;
esac

version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml)
test -n "$version"

binary="target/$target/release/patro"
test -x "$binary"

archive_name="patro-v$version-$target"
staging_root=$(mktemp -d)
trap 'rm -rf "$staging_root"' EXIT HUP INT TERM
package_root="$staging_root/$archive_name"

mkdir -p "$package_root/completions" "$package_root/man" dist
cp "$binary" "$package_root/patro"
cp README.md LICENSE THIRD_PARTY.md "$package_root"
cp completions/patro.bash completions/patro.fish completions/_patro "$package_root/completions"
cp man/patro.1 "$package_root/man"

tar -C "$staging_root" -czf "dist/$archive_name.tar.gz" "$archive_name"
