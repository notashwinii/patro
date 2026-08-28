# Patro Product and Technical Specification

**Status:** Draft for implementation
**Product:** Patro
**Category:** Unix command-line calendar and status-bar utility
**Primary implementation:** Rust
**Primary platforms:** Linux and macOS
**License intent:** Apache-2.0, pending dataset selection

## 1. Purpose

Patro is an offline dual-calendar application for people who use Bikram Sambat
(BS) and Gregorian (AD) dates in Unix environments.

It has four product requirements:

1. display a dual BS/AD calendar;
2. integrate with Waybar, Polybar, and i3bar through i3blocks;
3. look polished and remain easy to read in the terminal; and
4. be free to use, open source, portable, and documented for users other than
   its original author.

Patro is not intended to become a general date-conversion suite, a Panchang, or
a desktop calendar application.

## 2. Product definition

> Patro is a polished dual Bikram Sambat and Gregorian calendar for Unix
> terminals and status bars.

The terminal calendar is the primary experience. Status-bar output is the
ambient companion experience.

## 3. Primary users and jobs

### 3.1 Primary user

A Nepali Linux user running Waybar, Polybar, i3bar, or tmux who wants to see the
current BS date without opening a website or running a language-specific script.

### 3.2 Secondary user

A macOS or other Unix user who wants the same dual calendar in a terminal or a
scriptable bar such as SketchyBar or tmux.

### 3.3 Jobs to be done

- Open a terminal and understand the current BS month and its AD mapping.
- Identify today's date immediately.
- See which Gregorian date corresponds to any visible BS day without running a
  separate conversion command.
- Add a compact dual date to a status bar using one command from `PATH`.
- Install a trusted binary without cloning the maintainer's dotfiles.

## 4. Goals

The first stable release must:

- render the current BS month with a corresponding AD date for every day;
- render a requested BS year and month;
- make BS visually primary and AD visually secondary;
- handle BS months that cross Gregorian month or year boundaries;
- highlight today without relying only on color;
- adapt to common terminal widths;
- allow terminal users to browse adjacent BS months with the keyboard;
- emit plain, newline-terminated status text;
- emit compact, single-line Waybar JSON;
- work through Polybar and i3blocks without wrapper scripts;
- operate entirely offline;
- document its calendar data sources and supported range;
- build from source with stable Rust on supported Unix platforms; and
- publish checksummed release archives.

## 5. Non-goals

The first stable release will not include:

- a public `convert` command;
- arbitrary formatting expressions;
- a configuration file;
- events, public holidays, festivals, tithi, or astrology;
- calendar synchronization or ICS export;
- a background daemon;
- a native all-in-one i3bar streaming process;
- accounts, telemetry, analytics, or networking;
- self-update functionality;
- Windows-specific support; or
- automatic modification of user configuration files.

These exclusions keep the product centered on its four requirements.

## 6. Product behavior

### 6.1 Command surface

```text
patro
patro cal [BS_YEAR BS_MONTH] [--interactive]
patro status [--output text|waybar]
```

Global presentation options:

```text
--color auto|always|never
--digits devanagari|latin
--help
--version
```

Calendar options, available on `patro cal`:

```text
--compact
--interactive
--width <COLUMNS>
```

`--width` exists for deterministic rendering, screenshots, tests, and terminals
whose width cannot be detected. It does not persist between invocations.

### 6.2 `patro`

Running `patro` is equivalent to `patro cal`.

It determines the host's current local Gregorian date, converts it to BS, and
renders the BS month containing that date.

### 6.3 `patro cal`

```console
patro cal
patro cal 2083 4
```

Behavior:

- With no arguments, render the current BS month.
- With a year and month, render that BS month.
- The year and month are always interpreted as BS.
- A year without a month is rejected in the first release; yearly calendars are
  outside scope.
- Months are numbered 1 through 12.
- The week begins on Sunday and ends on Saturday.
- Unsupported years and invalid month numbers produce an actionable error on
  stderr and a non-zero exit status.

With `--interactive`, Patro opens an alternate terminal screen instead of
printing a one-shot calendar. Left arrow or `h` moves to the previous BS month;
right arrow or `l` moves to the next; `t` returns to the current month; and
`q`, Escape, or Ctrl-C exits. The mode requires terminal stdin and stdout,
redraws after a terminal resize, and cannot be combined with `--width`.

### 6.4 `patro status`

Default output:

```text
२८ श्रावण · Aug 13
```

Requirements:

- exactly one newline-terminated line;
- no ANSI escape sequences;
- no logging or decoration on stdout;
- deterministic field order;
- local host date unless a future explicit timezone feature is added; and
- non-zero exit status with an error on stderr if the date is unsupported.

Explicit text output is equivalent:

```console
patro status --output text
```

### 6.5 Waybar output

```console
patro status --output waybar
```

Output is a single compact JSON object followed by a newline:

```json
{"text":"२८ श्रावण · Aug 13","tooltip":"Thursday, August 13, 2026\n२८ श्रावण २०८३","class":"patro"}
```

The initial schema contains only:

- `text`: compact dual date;
- `tooltip`: complete AD and BS dates separated by a newline; and
- `class`: stable CSS class `patro`.

JSON must be produced by a serializer, not string concatenation.

### 6.6 Standard streams and exit behavior

- Successful output goes to stdout.
- Errors go to stderr.
- Success returns exit code `0`.
- CLI usage errors return exit code `2`.
- Runtime, data, or unsupported-range errors return exit code `1`.
- No successful command writes diagnostic text to stderr.

## 7. Dual-calendar presentation

### 7.1 Default wide layout

```text
  श्रावण २०८३ · Shrawan 2083                         Jul–Aug 2026

  SUN       MON       TUE       WED       THU       FRI       SAT
  ───────────────────────────────────────────────────────────────
   २४        २५        २६        २७       ●२८        २९        ३०
  Aug 09    Aug 10    Aug 11    Aug 12    Aug 13    Aug 14    Aug 15
```

The example illustrates hierarchy and is not a normative golden calendar row.
Actual dates always come from the conversion core.

### 7.2 Visual hierarchy

- BS month and year appear first in both Nepali and English transliteration.
- The Gregorian month range appears as secondary header information.
- Weekday headings use stable three-letter English abbreviations.
- BS numbers are the primary row and use bold weight when styling is enabled.
- AD dates sit immediately below their corresponding BS dates.
- AD dates use dim styling where supported.
- Today uses a `●` marker as well as bold/reverse styling.
- Saturday may receive a restrained accent, but meaning must not depend on it.
- Cells are separated by whitespace rather than individual borders.

### 7.3 Color behavior

`--color auto` is the default.

In automatic mode, color is enabled only when stdout is an interactive terminal.
Color is disabled when output is redirected or piped.

Patro respects the `NO_COLOR` environment variable in automatic mode. An
explicit `--color always` overrides it; `--color never` always disables ANSI
styling. This precedence is documented and tested.

Patro should use the terminal's existing foreground and background rather than
painting a custom theme. Bold, dim, reverse, and a small number of ANSI palette
accents are more portable across dark and light terminals than fixed RGB colors.

### 7.4 Width behavior

The renderer has three modes:

1. **Wide:** at least 71 columns. Each AD cell includes a short month name and
   day, such as `Aug 13`.
2. **Compact:** 45 through 70 columns, or when `--compact` is passed. AD cells
   use day numbers while the header communicates the Gregorian month range.
3. **Too narrow:** below 45 columns. Return a concise message explaining the
   minimum width.

When stdout is not interactive, the renderer uses a deterministic 80-column
wide layout. `patro cal --width COLUMNS` explicitly overrides detection for
scripts, screenshots, and bug reports.

The exact thresholds may be adjusted during visual testing, but the modes and
their deterministic behavior are part of the contract.

### 7.5 Unicode and numeral behavior

- Source and output are UTF-8.
- Default BS digits are Devanagari.
- AD digits remain Latin.
- `--digits latin` changes BS digits to Latin without changing month names.
- Alignment uses Unicode display width, not bytes or scalar-value count.
- ANSI control sequences are never included in width calculations.
- The README notes that the user's terminal font must contain Devanagari glyphs
  and shows `--digits latin` as a fallback.

## 8. Status-bar compatibility

### 8.1 Output strategy

Plain text is the universal interface. A dedicated mode is added only when the
consumer requires a different protocol.

| Consumer | Command | Contract |
| --- | --- | --- |
| Waybar | `patro status --output waybar` | One compact Waybar JSON object |
| Polybar | `patro status` | One plain newline-terminated line |
| i3blocks/i3bar | `patro status` | First output line becomes `full_text` |
| tmux | `patro status` | Shell command substitution |
| SketchyBar | `patro status` | Plugin assigns text to the item label |

### 8.2 Waybar

Repository example: `integrations/waybar.jsonc`

```jsonc
"custom/patro": {
  "exec": "patro status --output waybar",
  "return-type": "json",
  "interval": 60
}
```

Patro does not prescribe the user's bar position, CSS theme, font, terminal, or
click action.

### 8.3 Polybar

Repository example: `integrations/polybar.ini`

```ini
[module/patro]
type = custom/script
exec = patro status
interval = 60
```

No Polybar markup is emitted by Patro. Users retain control of colors and
padding in Polybar configuration.

### 8.4 i3blocks and i3bar

Repository example: `integrations/i3blocks.conf`

```ini
[patro]
command=patro status
interval=60
```

i3bar expects a continuous status protocol and normally receives it from
i3blocks or i3status. Patro should not replace that whole stream because doing
so makes it difficult to compose with other blocks.

A direct i3bar streaming mode is therefore a non-goal. i3blocks is the supported
i3bar integration.

### 8.5 tmux

Repository example: `integrations/tmux.conf`

```tmux
set -g status-right '#(patro status) | %H:%M'
```

### 8.6 SketchyBar

Repository example: `integrations/sketchybar.sh`

```sh
#!/bin/sh
sketchybar --set "$NAME" label="$(patro status)"
```

This wrapper is necessary because SketchyBar plugins update item properties
rather than displaying command stdout directly.

## 9. Calendar-data policy

### 9.1 Why data is the first milestone

The BS civil calendar has year-specific month lengths. Implementations reviewed
for this project use lookup data anchored to a known Gregorian date rather than
assuming a simple repeating leap-year rule.

The initial product table is normalized from the MIT-licensed
[`skshetry/bscal`](https://github.com/skshetry/bscal) lookup table at commit
`ecdbd6925391c369497e27d7c9722e73f7ac77e1`. It covers BS 1970–2100 and uses
the anchor BS 1970-01-01 = AD 1913-04-13. The source lookup file's SHA-256 is
`707cb62fa7df8f880d246c9d5ab8a313ac57385005a0e5222913c7d634f6c955`.

The project does not vendor third-party source repositories, candidate inputs,
or audit tooling. Patro contains only the compact normalized runtime table it
uses. Round-trip tests prove internal consistency, not factual correctness. The
pinned-source audit and independent golden pairs are recorded in
[`DATA_REVIEW.md`](DATA_REVIEW.md).

### 9.2 Runtime table and provenance

[`src/calendar/data.rs`](../src/calendar/data.rs) is the source of the compact
runtime table. Its module documentation records the selected source, immutable
commit, source-file hash, license, supported BS range, and anchor. The README
repeats this information for users without adding third-party inputs to the
repository.

### 9.3 Compile-time validation

The table is a fixed Rust array rather than a runtime-parsed data file. Its
compile-time checks reject month lengths outside 29 through 32 days and years
whose total is outside 365 through 366 days. The array dimensions enforce the
inclusive, continuous BS 1970–2100 range and exactly 12 months per year.

No JSON, CSV, or TOML parsing occurs during build or command startup.

### 9.4 Correction policy

Calendar corrections are user-visible behavior changes even when they fix a bug.
Every data correction must include:

- a source or reproducible justification;
- a regression test;
- a changelog entry naming the affected range; and
- an incremented dataset version.

The program version and dataset version are related but distinct.

## 10. Conversion architecture

### 10.1 Core types

```rust
struct BsDate {
    year: i32,
    month: u8,
    day: u8,
}

struct CalendarCell {
    bs_day: u8,
    ad_date: chrono::NaiveDate,
    is_today: bool,
}

struct MonthView {
    bs_year: i32,
    bs_month: u8,
    ad_start: chrono::NaiveDate,
    ad_end: chrono::NaiveDate,
    weeks: Vec<[Option<CalendarCell>; 7]>,
}
```

The actual Rust representation may use arrays or small vectors differently, but
the separation between date data, calendar layout, and presentation is required.

### 10.2 Ordinal conversion

Use a verified anchor pair:

```text
BS anchor date ↔ AD anchor date
```

Conversion works through a signed day offset:

```text
BS date → days since anchor → Gregorian date
Gregorian date → days since anchor → BS date
```

Precompute cumulative days at the start of every BS year. Gregorian-to-BS
conversion uses binary search to select a year, then walks at most 12 months.

The core must validate a BS day against the selected month's real length before
adding an offset. It must never allow an oversized day to spill silently into
the next month.

### 10.3 Gregorian operations

Use `chrono::NaiveDate` for Gregorian validation, addition, subtraction, and
weekday calculation. Do not use:

- JavaScript-style `Date.parse`;
- milliseconds-per-day arithmetic;
- local timestamps for date conversion; or
- `SystemTime / 86_400` to calculate the local date.

The CLI obtains today with the host local calendar date, then passes an explicit
Gregorian date into the pure conversion layer. Conversion code never reads the
clock.

### 10.4 Month generation

To construct a BS month:

1. Validate the BS year and month.
2. Convert the first BS day to AD.
3. Determine the weekday of that AD date.
4. Get the number of days in the BS month.
5. Create one cell per BS day by adding an offset to the first AD date.
6. Place cells into Sunday-first weeks.
7. Compare each AD date with the injected local date to mark today.

This guarantees that Gregorian month and year transitions appear correctly in
the dual view.

## 11. Technical decisions

### 11.1 Language and repository shape

Use stable Rust and one Cargo package containing a binary and internal library
modules. Do not begin with a multi-crate workspace.

Rationale:

- a single native binary meets the portability requirement;
- Rust has strong date, CLI, JSON, and Unicode-width libraries;
- one package simplifies releases, Cargo installation, and versioning; and
- a public reusable calendar library is not a product requirement.

### 11.2 Dependencies

Expected runtime dependencies:

- `clap` for CLI parsing;
- `chrono` for Gregorian dates and the host local date;
- `serde` and `serde_json` for protocol-safe Waybar JSON;
- `unicode-width` for terminal layout; and
- `terminal_size` for automatic layout selection; and
- `crossterm` for raw keyboard input, alternate-screen lifecycle, and resize
  events in the opt-in interactive calendar.

Expected development dependencies:

- a CLI assertion library;
- a snapshot-testing library; and
- dependency/license auditing tools.

Dependencies must be reviewed for license compatibility and unnecessary default
features before the first release.

### 11.3 Opt-in interactive terminal mode

`patro cal --interactive` uses Crossterm rather than a widget framework. It
keeps the existing string renderer as the calendar layout source, then adds raw
input, an alternate screen, cursor control, and resize events around it.

The mode is deliberately opt-in: the default calendar, `today`, and status-bar
commands remain one-shot and shell-friendly. A cleanup guard restores the main
screen, cursor, line wrapping, and terminal input mode on every normal exit or
runtime error. `--color never` disables calendar styling, while the browser
still emits the terminal-control sequences required to redraw and restore its
own screen.

### 11.4 Rendering model

The renderer should build semantic styled spans before producing ANSI text.
Width calculation happens on unstyled content. ANSI encoding is the final step.

Suggested style roles:

```text
Title
SecondaryHeader
Weekday
BsDate
AdDate
Saturday
Today
Divider
```

The ANSI-free renderer uses the same roles but emits plain text and structural
markers only.

### 11.5 No persistent configuration in v1

Flags keep behavior explicit and examples reproducible. A configuration file is
not needed to meet the four requirements and risks making status output differ
unexpectedly between machines.

## 12. Proposed repository structure

```text
patro/
├── .github/
│   ├── ISSUE_TEMPLATE/
│   ├── pull_request_template.md
│   └── workflows/
│       ├── ci.yml
│       └── release.yml
├── docs/
│   ├── IMPLEMENTATION_ROADMAP.md
│   ├── PRODUCT_SPEC.md
│   └── RELEASING.md
├── integrations/
│   ├── waybar.jsonc
│   ├── polybar.ini
│   ├── i3blocks.conf
│   ├── tmux.conf
│   └── sketchybar.sh
├── src/
│   ├── main.rs
│   ├── cli.rs
│   ├── calendar/
│   │   ├── data.rs
│   │   └── mod.rs
│   ├── date/
│   │   └── mod.rs
│   ├── render/
│   │   └── mod.rs
│   ├── numerals.rs
│   ├── status.rs
│   └── style.rs
├── tests/
│   ├── calendar.rs
│   ├── cli.rs
│   ├── conversion.rs
│   └── snapshots/
├── CHANGELOG.md
├── CODE_OF_CONDUCT.md
├── CONTRIBUTING.md
├── Cargo.lock
├── Cargo.toml
├── LICENSE
├── README.md
├── SECURITY.md
└── THIRD_PARTY.md
```

For an application, `Cargo.lock` is committed.

## 13. Testing and quality gates

### 13.1 Data tests

- Exactly 12 months for every supported year.
- Valid month and year totals.
- Continuous, ordered year range.
- Dataset version and provenance present.

### 13.2 Conversion tests

- Independent known BS↔AD pairs.
- First and last supported dates.
- Every BS month boundary.
- Gregorian month, year, and leap-day boundaries.
- Exhaustive BS→AD→BS round trips.
- Exhaustive AD→BS→AD round trips over the derived supported AD range.
- Adjacent supported BS dates map to adjacent AD dates.
- Invalid BS days are rejected rather than normalized.

Round trips demonstrate consistency but are never the only correctness oracle.

### 13.3 Calendar-model tests

- Correct weekday placement of day 1.
- Every BS day appears exactly once.
- Empty cells appear only before day 1 and after the final day.
- AD dates increase by one per populated cell.
- Gregorian month and year transitions.
- Today is marked only when it is in the rendered month.

### 13.4 Renderer tests

Snapshot tests cover:

- wide and compact modes;
- Devanagari and Latin digits;
- color disabled and enabled;
- months using five and six visual weeks;
- a month crossing a Gregorian year;
- today highlighted; and
- output under `NO_COLOR`.

Snapshot inputs use an injected date and explicit width. Tests never depend on
the real current day or the developer's terminal.

### 13.5 Status output tests

- Text is exactly one newline-terminated line.
- Text contains no ANSI escape sequences.
- Waybar output is exactly one JSON object per line.
- Waybar JSON parses successfully.
- Required keys and class are stable.
- Tooltip newline is represented correctly.
- Unsupported dates return no stale success output.

### 13.6 CI gates

Every pull request runs:

- formatting checks;
- Clippy with warnings denied for project code;
- unit and integration tests;
- release-mode build;
- dependency vulnerability and license checks; and
- Linux and macOS test jobs.

The minimum supported Rust version is documented once selected and checked in
CI after the initial implementation stabilizes.

## 14. Portability

### 14.1 Support tiers

**Tier 1: tested and released**

- Linux x86_64
- Linux aarch64
- macOS x86_64
- macOS aarch64

**Tier 2: expected to build from source**

- FreeBSD and other Unix-like systems supported by stable Rust and the selected
  dependencies

Tier 2 means issues and patches are welcome, not that every platform receives a
maintainer-built binary.

### 14.2 Portability rules

- No hard-coded home directories or usernames.
- No dependency on a particular shell for core commands.
- No Linux-only API in the conversion or rendering path.
- No required system daemon, database, font package, or network service.
- Integration examples call `patro` through `PATH`.
- Platform-specific integrations live in separate files.
- Error messages do not expose build-machine paths.

## 15. Packaging and release strategy

### 15.1 Lessons from established projects

Waybar and Polybar maintain clear build instructions, stable release tags,
licenses, contribution paths, and package-manager documentation. They allow
distribution maintainers to package the project instead of pretending every
third-party package is maintained by the core team.

Established Rust CLIs such as `bat` and Starship combine:

- crates.io installation;
- prebuilt archives for common targets;
- checksums and signed release metadata;
- build-from-source instructions; and
- package-manager listings that distinguish official from community packages.

Patro should follow that model at a scale appropriate to a small project.

### 15.2 Release channels

Release order:

1. GitHub release archives.
2. crates.io via `cargo install --locked patro` if the name is available.
3. Cargo Binstall metadata pointing to GitHub archives.
4. A maintained Homebrew tap for macOS and Linux users.
5. AUR and Nix packages once volunteers or maintainers can test them.
6. Official distribution repositories when downstream maintainers adopt Patro.

Do not launch with `.deb`, RPM, AUR, Nix, Homebrew, and every distribution at
once. Each packaging channel creates an ongoing update and support obligation.

### 15.3 Release targets

Initial binary targets:

```text
x86_64-unknown-linux-musl
aarch64-unknown-linux-musl
x86_64-apple-darwin
aarch64-apple-darwin
```

Linux musl builds are preferred for portable release archives, provided local
timezone detection and Unicode behavior pass integration tests.

GNU Linux builds may be added if musl exposes compatibility problems.

### 15.4 Archive format and contents

Archive naming:

```text
patro-v<VERSION>-<TARGET>.tar.gz
```

Each archive contains:

```text
patro
README.md
LICENSE
THIRD_PARTY.md
completions/
man/
```

Shell completions and a man page may be generated from the CLI definition during
the release build. Their absence must not block the earliest development
snapshots, but they are required for the first stable release.

### 15.5 Release automation

Tags use `vMAJOR.MINOR.PATCH`.

The release workflow must:

1. verify that the tag and Cargo package version agree;
2. run the full quality suite;
3. build every Tier 1 artifact;
4. test each built binary with `--version`, `status`, and a fixed calendar;
5. package the binary and required documents;
6. generate `SHA256SUMS`;
7. create a GitHub release with changelog notes;
8. attach all archives and checksums; and
9. publish to crates.io only after artifacts succeed.

Use a maintained Rust release tool such as cargo-dist or a small reviewed GitHub
Actions workflow. Generated release automation must still be committed and
reviewable.

### 15.6 Release security

- Pin third-party GitHub Actions to immutable commit SHAs where practical.
- Give workflows the minimum required permissions.
- Protect release environments and publishing tokens.
- Use crates.io trusted publishing when available and appropriate.
- Sign release tags or use GitHub's verified release provenance.
- Publish checksums for every binary archive.
- Generate an SBOM when the release tooling supports it reliably.

### 15.7 Package-manager policy

The README distinguishes:

- **official:** GitHub archives and crates.io releases produced by this
  repository; and
- **community:** Homebrew, AUR, Nix, BSD ports, or distribution packages not
  controlled by the project.

Community packages are linked only after their maintainers and update process
are known. Patro never instructs users to trust an unrelated download website.

## 16. Open-source project requirements

### 16.1 License

Patro is licensed under Apache-2.0. It permits use, modification, and
commercial redistribution and includes a patent grant. The selected calendar
table is derived from MIT-licensed `skshetry/bscal`, a compatible source whose
required notice appears in `THIRD_PARTY.md`.

`THIRD_PARTY.md` lists direct dependencies and all imported or derived code and
data. Calendar data does not silently inherit the project's license when its
source requires separate attribution.

### 16.2 Public repository baseline

Before the first public release, add:

- `README.md` with preview, installation, and integration examples;
- `LICENSE`;
- `THIRD_PARTY.md`;
- `CHANGELOG.md`;
- `CONTRIBUTING.md`;
- `CODE_OF_CONDUCT.md`;
- `SECURITY.md`;
- issue forms for bugs, calendar corrections, and feature requests;
- a pull-request template; and
- CI and release workflows.

### 16.3 Contribution behavior

Calendar corrections require a different issue template from ordinary bugs.
The reporter should provide:

- affected BS and AD dates;
- the observed and expected mapping;
- the source supporting the correction; and
- the source's publication date or edition.

Maintainers do not merge calendar changes based only on screenshots from an
unidentified website.

### 16.4 Security policy

The security policy should explain that Patro is offline and processes no
untrusted network data, while still accepting private reports for:

- dependency vulnerabilities;
- unsafe parsing or terminal escape injection;
- malicious release artifacts; and
- compromised publishing infrastructure.

## 17. README contract

The public README must answer these questions in order:

1. What is Patro?
2. What does it look like?
3. Is it implemented and stable?
4. How do I install it?
5. How do I run the dual calendar?
6. How do I add it to my status bar?
7. Which systems and dates are supported?
8. Where did the calendar data come from?
9. How do I report an incorrect date?
10. How do I build and contribute?
11. What license applies?

README examples must:

- use `patro` from `PATH`;
- avoid absolute user-specific paths;
- avoid assuming a particular terminal emulator;
- separate Waybar, Polybar, i3blocks, tmux, and SketchyBar instructions;
- distinguish planned features from released features; and
- match tested files in `integrations/` rather than duplicate untested snippets.

## 18. Implementation milestones

### Milestone 0: Data contract

- Select the supported source, range, and anchor.
- Normalize the runtime table without vendoring upstream source code or inputs.
- Validate table shape and month lengths at compile time.
- Record source commit, source-file hash, and license beside the product table.
- Add independently sourced golden dates and complete provenance review.
  **Completed in R8.**

**Exit condition:** conversion data is reviewable, licensed, continuous, and
independently testable.

### Milestone 1: Conversion core

- Create the Rust package.
- Implement `BsDate` and both conversion directions.
- Add exhaustive round-trip, boundary, and invalid-input tests.
- Expose a readable `patro today` dual-date summary.

**Exit condition:** every supported date passes continuity and round-trip tests,
and independently sourced golden dates establish factual correctness.

### Milestone 2: Calendar model

- Build `MonthView` without terminal formatting. **Completed in R2.**
- Handle Gregorian boundaries. **Covered by month-model tests.**
- Inject today's date for deterministic tests. **The builder receives it as an
  explicit argument.**

**Exit condition:** model tests prove every cell and mapping is correct.

### Milestone 3: Terminal renderer

- Implement wide and compact modes. **Completed in R3 with `patro cal`.**
- Add bilingual headers and digit conversion. **Completed for the initial
  ANSI-free renderer.**
- Add ANSI roles, TTY detection, and `NO_COLOR`. **Completed in R4.**
- Perform visual review on dark and light terminals. **Completed in R4.**

**Exit condition:** snapshots are stable and the calendar is readable at every
supported width without color.

### Milestone 4: Status bars

- Implement stable text and Waybar JSON output. **Completed in R6.**
- Add and test all integration files. **Completed in R7.**
- Confirm one-minute polling has negligible overhead. **Completed in R9 through
  repeated release-binary status checks.**

**Exit condition:** Waybar, Polybar, and i3blocks/i3bar examples work by copying
their repository snippets and invoking `patro` from `PATH`.

### Milestone 5: Public release

- Complete open-source policy files. **Completed in R9.**
- Add CI, release automation, man page, and completions. **Completed in R9.**
- Produce Tier 1 archives and checksums. **Completed by the tagged release
  workflow in R9; no release has been published yet.**
- Publish the README preview and installation instructions. **Completed in R9.**

**Exit condition:** a new user on a clean supported system can install Patro,
render the current dual calendar, and add the status text to a bar without any
maintainer-specific files.

## 19. Acceptance criteria for v1.0

Patro v1.0 is ready when:

- the calendar dataset has documented provenance and licensing;
- the supported BS and AD ranges are explicit;
- every supported date passes exhaustive conversion tests;
- `patro` and `patro cal` render the correct current dual month;
- `patro cal <year> <month>` handles Gregorian boundaries;
- the default calendar is readable at the documented minimum width;
- `patro cal --interactive` can move across BS month and year boundaries and
  restores the terminal after quitting;
- today is identifiable without color;
- redirected calendar output contains no unexpected ANSI escapes;
- `patro status` works in Polybar and i3blocks/i3bar;
- `patro status --output waybar` emits valid single-line JSON;
- Linux and macOS CI are green;
- Tier 1 release archives and checksums are published;
- the README contains tested, non-machine-specific examples; and
- the repository has a real open-source license and third-party attribution.

## 20. Risks and unresolved decisions

### Blocking before implementation

- Select the authoritative calendar dataset.
- Resolve observed dataset disagreements.
- Verify the anchor date.
- Confirm the copyright holder and final license.
- Confirm that `patro` is available as the crates.io package and intended binary
  name.

### Can be decided during implementation

- Exact compact-layout threshold.
- Exact English transliteration of each BS month.
- Whether Saturday receives an accent by default.
- The minimum supported Rust version.
- cargo-dist versus a small custom release workflow.
- Whether Linux releases include both musl and GNU variants.

## 21. Research references

Calendar implementations reviewed:

- [medic/bikram-sambat](https://github.com/medic/bikram-sambat)
- [harilvfs/npltz](https://github.com/harilvfs/npltz)
- [skshetry/bscal](https://github.com/skshetry/bscal)
- [4mritGiri/npdatetime](https://github.com/4mritGiri/npdatetime)

Status-bar contracts reviewed:

- [Waybar custom modules](https://github.com/Alexays/Waybar/wiki/Module:-Custom)
- [Polybar script modules](https://github.com/polybar/polybar/wiki/Module:-script)
- [i3blocks documentation](https://vivien.github.io/i3blocks/)
- [SketchyBar item scripting](https://felixkratz.github.io/SketchyBar/config/items)

Open-source packaging and repository conventions reviewed:

- [Waybar](https://github.com/Alexays/Waybar)
- [Polybar](https://github.com/polybar/polybar)
- [Starship](https://github.com/starship/starship)
- [bat](https://github.com/sharkdp/bat)

These projects informed Patro's public documentation shape, integration files,
release archives, checksums, contribution policies, and distinction between
official and community-maintained packages.
