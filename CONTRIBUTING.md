# Contributing to Patro

Thanks for helping make the terminal calendar accurate and pleasant to use.

## Before you start

- Discuss a substantial change in an issue before opening a large pull request.
- Keep each pull request focused on one behavior or maintenance concern.
- Do not add machine-specific paths, configuration, generated build output, or
  vendored repositories.
- Run the full local quality gate before requesting review:

  ```console
  ./scripts/check.sh
  ```

The project targets stable Rust and declares Rust 1.85.0 as its MSRV. Install
the required tools with:

```console
rustup toolchain install stable --component rustfmt --component clippy
```

## Calendar data corrections

Calendar data is user-visible product behavior. Open the calendar-correction
issue form and include the affected BS and AD dates, expected mapping, and a
source with its publication date or edition. Do not submit a correction based
only on an unidentified website or screenshot.

A data change must include provenance, a regression test, an update to
[`docs/DATA_REVIEW.md`](docs/DATA_REVIEW.md) when applicable, and a changelog
entry.

## Pull requests

Use conventional commit-style subjects where practical. Explain the user-facing
effect, test coverage, and any documentation changes. Contributions are
licensed under the repository's [Apache-2.0 license](LICENSE).

## Reporting security issues

Do not open a public issue for a suspected security vulnerability. Follow
[SECURITY.md](SECURITY.md).
