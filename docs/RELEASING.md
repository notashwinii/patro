# Releasing Patro

This runbook prepares and verifies a release. It does not authorize publishing:
creating tags, GitHub Releases, or crates.io packages remains a maintainer
action.

## Prerequisites

- A clean working tree on the release commit.
- A version in `Cargo.toml` that follows Semantic Versioning.
- An updated `CHANGELOG.md` and any relevant data-review documentation.
- Access to the repository's release environment and its GitHub Actions
  permissions.

## Local release gate

Run these commands before creating a tag:

```console
./scripts/check.sh
cargo package --allow-dirty --list
cargo publish --dry-run
```

`cargo publish --dry-run` validates packaging and registry acceptance but does
not publish. Recheck that the package name remains available immediately before
the first real publication.

## Clean-install rehearsal

Install into a new temporary prefix, then exercise the public command surface:

```console
release_root=$(mktemp -d)
cargo install --path . --root "$release_root" --locked
"$release_root/bin/patro" --version
"$release_root/bin/patro" status
"$release_root/bin/patro" status --output waybar
"$release_root/bin/patro" cal 2083 4 --today 2026-08-13 --width 80
rm -rf "$release_root"
```

## Tag and automation

After local review, create a signed `vMAJOR.MINOR.PATCH` tag whose version
matches `Cargo.toml`. Pushing that tag triggers `.github/workflows/release.yml`.
The workflow verifies the tag, runs the quality and packaging gates, builds the
four Tier 1 target archives, smoke-tests each binary, generates `SHA256SUMS`,
and creates a GitHub Release.

The workflow intentionally does not publish to crates.io. Perform that
irreversible action separately after checking the release assets and checksums.

## Post-release checks

- Download an archive for each platform and verify its SHA-256 checksum.
- Install the crate only after the release assets are accepted.
- Confirm `patro`, `patro status`, and the documented status-bar examples work
  from `PATH` on a clean supported system.
- Add downstream package-manager links only once their maintainers and update
  process are known.
