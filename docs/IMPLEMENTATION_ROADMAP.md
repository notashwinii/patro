# Patro Implementation Roadmap

**Status:** R9 complete; first tagged release is intentionally pending
**Product contract:** [PRODUCT_SPEC.md](PRODUCT_SPEC.md)
**Implementation:** Rust 2024, single Cargo package, one-shot CLI
**Last reviewed:** 2026-08-13

This document turns the product specification into small, reviewable delivery
slices. It is an execution plan, not a second product specification. When the
two documents differ, update the product specification and record the decision
before changing behavior.

## 1. Outcome and critical path

Patro v1 has four promises:

1. BS and Gregorian dates appear together in a readable terminal calendar.
2. The same binary provides status output for Waybar, Polybar, and
   i3blocks/i3bar.
3. Output remains useful without ANSI color and at constrained widths.
4. The project is free, open source, portable, and installable without a
   language runtime.

The calendar is only as correct as its month-length table and anchor date.
Therefore the release critical path is:

```text
repository bootstrap
        ↓
data provenance and reconciliation
        ↓
pure BS ↔ AD conversion
        ↓
calendar model
        ↓
plain renderer → styled renderer
        ↓
status protocols and integration examples
        ↓
portable packages and public release
```

Repository bootstrap may proceed while the data is being investigated. No
calendar output should be presented as correct until the data gate closes.

## 2. Decisions made before coding

These choices should not be reopened during routine implementation unless a
test or platform constraint disproves them.

| Area | Decision | Reason |
| --- | --- | --- |
| Language | Stable Rust, edition 2024 | Native, portable binary and strong type-level validation |
| Repository | One Cargo package | The product is one small CLI; a workspace would add ceremony |
| Runtime | One-shot process | Works in scrollback, pipes, and status-bar polling |
| UI | Custom text renderer plus opt-in browser | Crossterm adds raw input and redraw lifecycle without replacing the tested string renderer |
| Conversion | Verified table plus an anchor pair | BS month lengths vary by year |
| Gregorian dates | `chrono::NaiveDate` | Avoid timestamp and timezone arithmetic in conversion |
| Universal bar protocol | ANSI-free, newline-terminated text | Polybar, i3blocks, tmux, and scripts can consume it |
| Waybar protocol | One compact JSON object per invocation | Matches Waybar custom-module behavior |
| Configuration | CLI flags only in v1 | Reproducible output and fewer machine-specific failures |
| Network | None at runtime | Calendar and status behavior must work offline |
| Unsafe Rust | Forbidden unless an ADR explicitly justifies it | No current requirement needs unsafe code |

The direct i3bar streaming protocol remains out of scope. i3blocks is the
supported bridge to i3bar.

## 3. Repository bootstrap

Bootstrap is one reviewable change. It establishes constraints but implements
no date behavior.

### 3.1 Files to create

```text
Cargo.toml
Cargo.lock
rust-toolchain.toml
rustfmt.toml
.gitignore
src/main.rs
src/cli.rs
src/date/mod.rs
src/calendar/mod.rs
src/render/mod.rs
src/status.rs
tests/cli.rs
scripts/check.sh
```

Use a root package rather than a virtual workspace. Keep `main.rs` thin: parse
arguments, obtain the local date once, call the appropriate application
function, print successful output to stdout, and print diagnostics to stderr.

### 3.2 Toolchain policy

- Declare `edition = "2024"`.
- Start with a provisional MSRV of Rust 1.85.0, the first stable release with
  Rust 2024 support. Confirm it after resolving dependencies.
- Let `rust-toolchain.toml` track `stable` and request `rustfmt` and `clippy`.
- Test both `stable` and the declared MSRV in CI.
- Commit `Cargo.lock` because Patro is an application.
- Do not pin the project to the maintainer's locally installed Rust version.

The contributor setup is:

```console
rustup toolchain install stable --component rustfmt --component clippy
cargo check
```

Optional offline Rust documentation is installed with:

```console
rustup component add rust-docs
rustup doc --book
rustup doc --std
```

### 3.3 Initial lint policy

Put project-wide lints in `Cargo.toml` rather than distributing attributes
through modules:

```toml
[lints.rust]
unsafe_code = "forbid"

[lints.clippy]
all = { level = "deny", priority = -1 }
pedantic = { level = "warn", priority = -1 }
dbg_macro = "deny"
todo = "deny"
unimplemented = "deny"
```

Do not enable Clippy's entire `restriction` group. Select individual lints when
they prevent a concrete defect. Tests may use `unwrap` when it makes the failed
assertion clearer; production conversion and rendering paths may not panic on
user or dataset input.

### 3.4 Dependency policy

Begin with only dependencies required by a completed slice:

- `clap` for parsing and generated help;
- `chrono` for Gregorian dates, weekdays, and obtaining today's local date;
- `serde` and `serde_json` only when Waybar output is implemented;
- `unicode-width` only when the renderer needs measured display width; and
- `terminal_size` only when automatic width selection is implemented.

Likely development dependencies are `assert_cmd` for process-level CLI tests
and `insta` for reviewed renderer snapshots. Add them in their implementing
slice rather than in bootstrap.

For every dependency:

1. record why it is needed in the change that adds it;
2. disable unnecessary default features;
3. confirm its license and MSRV;
4. commit the resulting lockfile; and
5. remove it if the standard library is simpler and equally portable.

Avoid a general-purpose error crate initially. Domain errors should be small,
typed enums with actionable messages. Add `thiserror` only if manual
implementations become repetitive; do not expose `anyhow::Error` from domain
modules.

### 3.5 Bootstrap acceptance gate

The slice is complete when all of these commands succeed:

```console
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-targets --all-features
cargo build --release --locked
```

The placeholder binary may expose `--help` and `--version`, but must not print a
fake calendar.

## 4. Clean architecture boundary

Patro should remain a small program with explicit dependency direction:

```text
CLI and host environment
        ↓
application orchestration
        ↓
date conversion ──→ calendar model
        ↓                    ↓
        └──────────── render/status formatting
```

### 4.1 Module responsibilities

| Module | Owns | Must not own |
| --- | --- | --- |
| `cli` | Arguments, help, exit-code mapping | Date math, styling, bar-specific serialization |
| `date::data` | Validated generated month tables and supported range | Terminal or clock access |
| `date::convert` | `BsDate`, validation, ordinal conversion | Local time, text formatting |
| `calendar::model` | Weeks, cells, today marker | ANSI codes, terminal width |
| `render` | Layout, semantic styles, digit rendering | Date conversion rules |
| `status` | Stable text and Waybar payloads | Status-bar configuration files |

The clock and terminal width are boundary inputs. Tests pass explicit dates and
widths; domain code never reads global state.

### 4.2 Code rules

- Model invalid states with constructors and validated value types.
- Use one error type per boundary, not one catch-all error for the entire app.
- Keep conversion functions pure and deterministic.
- Prefer slices and fixed arrays for calendar data; allocate only for rendered
  output or variable week rows.
- Do not introduce traits until there are two real implementations or a test
  boundary that cannot be expressed with ordinary values.
- Do not introduce async code, a service layer, dependency injection framework,
  logging framework, or configuration framework in v1.
- Keep comments focused on invariants and non-obvious decisions. Public-facing
  behavior belongs in tests and user documentation.
- Use `pub(crate)` by default. A supported Rust library API is not a v1 product.

## 5. Phase 0 — calendar-data contract

**Completed for the initial product slice.** Patro embeds a normalized BS
1970–2100 table in `src/calendar/data.rs`, selected from the MIT-licensed
`skshetry/bscal` lookup table at commit
`ecdbd6925391c369497e27d7c9722e73f7ac77e1`. The source-file hash and anchor
(BS 1970-01-01 = AD 1913-04-13) live in the table's module documentation and
the README.

The repository intentionally contains no copied upstream source files,
candidate data, report, or reconciliation tool. The table is the product data
used at runtime; it has compile-time checks for month lengths and yearly totals
and incurs no parsing cost at build or startup.

**Completed for R8.** The pinned upstream source, hash, license, anchor, and
upper boundary were independently checked. Three reciprocal golden pairs from
two separate implementations are now regression tests. The evidence and
reproduction steps are recorded in [`DATA_REVIEW.md`](DATA_REVIEW.md). This
guards factual correctness; round-trip tests alone establish only consistency
with the selected table.

## 6. Phase 1 — conversion core

**Completed for the initial product slice.** The implementation provides the
smallest trustworthy domain API:

```rust
pub(crate) struct BsDate { /* validated fields */ }

pub(crate) fn bs_to_ad(date: BsDate) -> NaiveDate;
pub(crate) fn ad_to_bs(date: NaiveDate) -> Result<BsDate, DateError>;
```

### 6.1 Algorithm

- Precompute cumulative days at the start of each BS year.
- Convert both directions through a signed day offset from the verified anchor.
- Use binary search to select the BS year for AD→BS conversion.
- Walk at most 12 months after selecting a year.
- Reject an invalid BS day instead of normalizing it into the next month.
- Use `NaiveDate` operations; do not calculate dates through timestamps,
  milliseconds, or seconds-per-day constants.

### 6.2 Test gate

- The first and last supported dates have explicit tests.
- Every supported BS date passes BS→AD→BS (47,000+ dates).
- Invalid years, months, and days return typed errors without panicking.
- The `patro today --date YYYY-MM-DD` command has a deterministic integration
  test, while the default command uses the local host date.

Independent golden pairs and the reciprocal Gregorian-day property are release
gates. Round trips prove internal consistency, not factual correctness.

## 7. Phase 2 — calendar model

**Completed for the second product slice.** `MonthView` now provides a
presentation-neutral view containing:

- the BS year and month;
- Gregorian start and end dates;
- Sunday-first week rows;
- one validated BS day and Gregorian date per populated cell; and
- an explicit `is_today` flag.

The builder accepts the selected BS month and an injected Gregorian `today`.
It never reads the clock. `patro today` now uses its marked cell, so the model
is exercised by the installed command instead of existing only for tests.

Tests cover first-day placement, five- and six-row months, Gregorian month/year
transitions, increasing dates, exactly-once BS days, invalid month rejection,
and the today marker both inside and outside the selected month.

## 8. Phase 3 — readable terminal renderer

**Completed for the third product slice.** `patro cal [BS_YEAR BS_MONTH]`
renders an ANSI-free, Sunday-first dual calendar. The wide form puts abbreviated
Gregorian month/day labels below the primary Devanagari BS dates. `--compact`
uses Gregorian day numbers instead. A `●` identifies today without color, and
`--today YYYY-MM-DD` makes the marker deterministic for tests and bug reports.

The command defaults to the current BS month when no year/month are supplied;
supplying only one returns a concise runtime error. Tests cover wide and compact
output, the today marker, Gregorian year transitions, and output with no ANSI
escape sequences.

**Completed for the fourth product slice.** `patro cal` detects interactive
stdout width, chooses wide output at 71 or more columns, chooses compact output
from 45 through 70, and reports an error below 45. Redirected output falls back
to a deterministic 80-column wide layout; `--width COLUMNS` overrides it.

`--color auto` styles only interactive stdout and respects `NO_COLOR`.
`--color always` intentionally overrides `NO_COLOR`, and `--color never` emits
plain text. Semantic roles apply bold to BS values/headings, dim to secondary
Gregorian information/dividers, and bold reverse to the marked today cell.
Unicode display-width padding happens before ANSI encoding. `--digits latin`
preserves Nepali month names while replacing BS digits with Latin ones.

### 8.1 Required behavior

- BS is visually primary and the paired Gregorian date is directly beneath it.
- Today remains recognizable without color.
- Redirected output and `--color never` contain no ANSI escapes.
- `NO_COLOR` disables color.
- Unknown or constrained width selects a deterministic documented layout.
- Alignment uses terminal display width, not byte length or character count.

### 8.2 Visual and snapshot matrix

Use fixed month, today, width, color, and digit inputs for snapshots. Review at
least:

- wide and compact layouts;
- Devanagari and Latin digits;
- color always and color never;
- five- and six-week months;
- a Gregorian year transition;
- today highlighted; and
- dark and light terminal themes using common monospace fonts.

Snapshots catch drift; human review decides whether the result is attractive
and legible.

## 9. Phase 4 — CLI and status-bar outputs

Complete the public command surface:

```text
patro
patro cal [BS_YEAR BS_MONTH]
patro status [--output text|waybar]
```

### 9.1 CLI contract

**Completed for R5.** Bare `patro` delegates to the current-month calendar
path used by `patro cal`; `patro today` remains the concise dual-date summary.
The shared `CalendarArguments` type keeps the default and explicit calendar
paths on the same validation and rendering contract. Integration tests assert
that bare `patro` emits a readable calendar grid.

- Successful data goes to stdout.
- Diagnostics go to stderr.
- Every successful output is newline-terminated.
- Bad arguments and unsupported dates return stable non-zero exit categories.
- `--help` examples match tested behavior.

### 9.2 Status contract

**Completed for R6.** `patro status` emits one ANSI-free, newline-terminated
plain-text line. `patro status --output waybar` serializes exactly one JSON
object with the stable `text`, `tooltip`, and `class` keys. Both protocols share
the numeral and date-label formatter used by the terminal calendar, and tests
cover JSON parsing, tooltip newlines, and ANSI exclusion.

`patro status` emits exactly one ANSI-free line for Polybar, i3blocks/i3bar,
tmux, SketchyBar, and scripts. `--output waybar` emits exactly one compact JSON
object with stable keys. JSON is produced through serialization, never string
concatenation.

Add copyable, repository-tested files:

```text
integrations/waybar.jsonc
integrations/polybar.ini
integrations/i3blocks.conf
integrations/tmux.conf
integrations/sketchybar.sh
```

Tests parse the Waybar JSON, assert its one-line protocol, reject ANSI from
plain output, and run every documented invocation from `PATH` rather than a
developer-specific absolute path.

**Completed for R7.** The repository now includes Waybar, Polybar, i3blocks,
tmux, and SketchyBar examples. Tests parse the Waybar file, validate the shell
wrapper, and run each distinct status command through a test-local `PATH`.

## 10. Phase 5 — open-source and release readiness

Add the public-project baseline before the first tagged release:

```text
LICENSE
THIRD_PARTY.md
CONTRIBUTING.md
CODE_OF_CONDUCT.md
SECURITY.md
CHANGELOG.md
docs/RELEASING.md
.github/ISSUE_TEMPLATE/
.github/pull_request_template.md
.github/workflows/ci.yml
.github/workflows/release.yml
```

### 10.1 Continuous integration

Pull requests must run:

- formatting and Clippy with project warnings denied;
- all unit, integration, snapshot, doctest, and exhaustive conversion tests;
- stable and declared-MSRV builds;
- Linux and macOS jobs;
- release-mode locked build;
- dependency vulnerability checks; and
- dependency/source license checks.

Use a reviewed, pinned release tool only after the CLI and target matrix are
stable. Do not require contributors to install a project-specific global task
runner; `cargo` plus the POSIX `scripts/check.sh` entry point is sufficient.

### 10.2 Packaging gate

- `cargo package --list` contains all required source and data inputs and no
  maintainer-specific files.
- `cargo publish --dry-run` succeeds; publishing remains a separate explicit
  maintainer action.
- Tier 1 archives contain the binary, README, license, third-party notices,
  completions, and man page.
- Archives are produced for Linux x86_64/aarch64 and macOS x86_64/arm64, with
  SHA-256 checksums.
- Each artifact is smoke-tested with `--version`, `status`, and a fixed month.
- Installation instructions are tested from a clean environment.

Homebrew, AUR, and Nix definitions follow only after release artifacts and the
CLI are stable enough for downstream maintenance.

## 11. Review-sized implementation sequence

| Slice | Deliverable | Depends on | Exit signal |
| --- | --- | --- | --- |
| R0 | Git/Cargo bootstrap, toolchain, lints, check script | None | Clean no-op binary passes all gates |
| R1 | Embedded runtime table, BS↔AD conversion, `patro today` | R0 | Boundaries, invalid input, and exhaustive BS round trips pass |
| R2 | Presentation-neutral `MonthView` | R1 | Cell and boundary invariants pass |
| R3 | Readable `patro cal` wide and compact renderers | R2 | ANSI-free snapshots approved |
| R4 | Numerals, semantic styles, TTY/width policy | R3 | Visual matrix approved |
| R5 | Default `patro` and explicit `patro cal` CLI | R4 | Process-level command contract passes |
| R6 | Text and Waybar status outputs | R5 | Protocol tests pass |
| R7 | Waybar, Polybar, i3blocks, tmux, SketchyBar examples | R6 | Copy-paste checks pass |
| R8 | Independent golden dates and provenance review | R1 | Factual correctness is independently supported |
| R9 | Public policies, CI, release artifacts | R7, R8 | Clean-machine release rehearsal passes |
| R10 | Opt-in interactive month browser | R4, R5 | Keyboard, resize, and terminal-restoration checks pass |

Each slice should contain code, its tests, and the documentation affected by
that behavior. Avoid a separate cleanup phase by enforcing the quality gates in
every slice.

## 12. Definition of done for every slice

- Scope matches one row in the sequence above.
- New behavior has deterministic tests, including relevant error paths.
- No test depends on today's real date, terminal width, color capability, home
  directory, network, locale, or a maintainer-specific path.
- `scripts/check.sh` passes.
- No new dependency is unexplained or unused.
- User-visible behavior and examples are updated in the same change.
- Data corrections include provenance, regression coverage, dataset-version
  change, and changelog entry.
- There are no unexplained `allow` attributes, panics on input, placeholder
  `todo!`, or dead abstractions.

## 13. Immediate next action

All implementation slices are complete. Before the first tag, rerun the
release gate, confirm the package name remains available, and create the tag
only when the maintainer is ready for the release workflow to publish its
archives and checksums.

The `patro` package name was not present in the crates.io sparse index during a
2026-08-13 check. That is not a reservation; recheck immediately before the
initial publish and keep package and binary naming as an explicit release gate.

## 14. Maintainer references

Prefer versioned local documentation and upstream primary sources:

- [The Rust Programming Language](https://doc.rust-lang.org/stable/book/)
- [The Cargo Book](https://doc.rust-lang.org/stable/cargo/)
- [Cargo manifest format and lint configuration](https://doc.rust-lang.org/stable/cargo/reference/manifest.html)
- [Clippy documentation](https://doc.rust-lang.org/stable/clippy/)
- [The rustdoc book](https://doc.rust-lang.org/stable/rustdoc/)
- [Rust 2024 Edition Guide](https://doc.rust-lang.org/stable/edition-guide/rust-2024/)

Crate APIs must be read from the exact locked version through `cargo doc` or
that version's docs.rs page. Blog posts and copied snippets are not normative
for conversion correctness or protocol behavior.
