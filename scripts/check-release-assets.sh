#!/bin/sh

set -eu

version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml)
test -n "$version"

grep -F "patro $version" man/patro.1 >/dev/null
grep -F 'complete -F _patro patro' completions/patro.bash >/dev/null
grep -F 'complete -c patro' completions/patro.fish >/dev/null
grep -F '#compdef patro' completions/_patro >/dev/null

package_list=$(mktemp)
trap 'rm -f "$package_list"' EXIT HUP INT TERM
cargo package --allow-dirty --list >"$package_list"

for required_file in README.md LICENSE THIRD_PARTY.md completions/patro.bash completions/patro.fish completions/_patro man/patro.1; do
    grep -Fqx "$required_file" "$package_list"
done
