# Patro

> A polished dual Bikram Sambat and Gregorian calendar for Unix terminals and status bars.

Patro is a planned, offline-first command-line application that presents Bikram
Sambat (BS) and Gregorian (AD) dates together. Its two jobs are deliberately
small:

1. render a readable dual calendar in the terminal; and
2. provide stable output for desktop status bars.

Patro is a pre-1.0, release-ready implementation. It renders a readable
dual-date summary, a responsive dual-calendar month grid, and stable status
output for plain-text bars and Waybar.

Project documentation:

- [Product and engineering specification](docs/PRODUCT_SPEC.md)
- [Implementation roadmap](docs/IMPLEMENTATION_ROADMAP.md)

## Current terminal experience

```text
  श्रावण २८, २०८३
  Shrawan 28, 2083 · Thursday, 13 August 2026
```

BS dates are visually primary and use Devanagari digits. Their Gregorian
equivalent appears directly underneath.

## Current command

```console
# Current dual calendar
patro

# Concise current dual-date summary
patro today

# Render a particular Gregorian date (useful in scripts and bug reports)
patro today --date 2026-08-13

# Current BS month with paired Gregorian dates
patro cal

# A specific BS month with a deterministic today marker
patro cal 2083 4 --today 2026-08-13

# Use compact Gregorian day numbers below the primary BS dates
patro cal 2083 4 --compact

# Let the current terminal width choose wide or compact output automatically
patro cal

# Reproduce a particular width for a script, screenshot, or bug report
patro cal 2083 4 --width 70

# Control ANSI styling explicitly; auto is the default
patro --color never cal 2083 4

# Use Latin BS numerals if the terminal font lacks Devanagari digits
patro --digits latin cal 2083 4
```

The default command is equivalent to `patro cal`: it renders the current BS
month and marks today. `patro today` keeps the concise dual-date summary useful
in shell prompts and scripts. Both use the host's local calendar date;
conversion itself is pure and never reads the clock.

`patro` and `patro cal` render wide output at 71 columns or more and compact
output from 45 through 70 columns. They report an error below 45 columns. Width
is detected from interactive stdout; redirected output uses a deterministic
80-column wide layout unless `--width` is supplied. `--color auto` styles only
interactive stdout and respects `NO_COLOR`; `--color always` intentionally
overrides it. `--digits latin` retains Nepali month names while using Latin BS
digits.

## Status command

```console
# Compact, ANSI-free status-bar text
patro status

# Waybar-compatible JSON
patro status --output waybar
```

The default status text is intentionally portable:

```text
२८ श्रावण · Aug 13
```

## Status-bar integrations

Patro ships copyable examples for Waybar, Polybar, i3blocks/i3bar, tmux, and
SketchyBar in [`integrations/`](integrations). Each invokes `patro` through
`PATH`, so no example contains a machine-specific binary path.

### Waybar

[`integrations/waybar.jsonc`](integrations/waybar.jsonc) uses the dedicated JSON
output mode:

```jsonc
"custom/patro": {
  "exec": "patro status --output waybar",
  "return-type": "json",
  "interval": 60
}
```

### Polybar

[`integrations/polybar.ini`](integrations/polybar.ini) consumes the default
plain-text output:

```ini
[module/patro]
type = custom/script
exec = patro status
interval = 60
```

### i3blocks and i3bar

i3bar normally receives custom command output through i3blocks. Copy
[`integrations/i3blocks.conf`](integrations/i3blocks.conf):

```ini
[patro]
command=patro status
interval=60
```

Patro does not need to own the entire i3bar streaming protocol. i3blocks keeps
Patro composable with network, battery, audio, and other blocks.

### tmux

[`integrations/tmux.conf`](integrations/tmux.conf) includes:

```tmux
set -g status-right '#(patro status) | %H:%M'
```

### SketchyBar

The same plain output can be assigned to a SketchyBar label with
[`integrations/sketchybar.sh`](integrations/sketchybar.sh). Make the copied
script executable before configuring it as a plugin:

```sh
#!/bin/sh
sketchybar --set "$NAME" label="$(patro status)"
```

## Product principles

- **Dual by design:** BS and AD dates are shown together, not as separate modes.
- **Readable first:** typography, spacing, hierarchy, and Unicode alignment are
  product requirements.
- **Status-bar native:** plain text is the universal interface; specialized
  output is added only when a bar requires it.
- **Offline:** no conversion API, account, analytics, telemetry, or update check.
- **Portable:** one native binary with no language runtime required.
- **Honest about data:** the supported BS range and calendar sources are
  documented and dates outside that range are rejected.
- **Open source:** source, calendar-data provenance, tests, release process, and
  integration examples live in the public repository.

## Install from source

Patro supports Unix-like systems with stable Rust. From a checkout of this
repository, install it into Cargo's binary directory with:

```console
cargo install --path . --locked
patro --version
```

Run the source-quality gate first when building from a clone:

```console
./scripts/check.sh
```

The first tagged release will add checksummed archives for Linux x86_64/aarch64
and macOS x86_64/arm64. Cargo registry and package-manager installation are not
claimed until they are published and maintained.

## Data correctness

BS conversion requires a year-by-year table of month lengths. Patro's first
converter supports BS 1970–2100, anchored at BS 1970-01-01 = AD 1913-04-13.
The compact runtime table is part of the product code in
[`src/calendar/data.rs`](src/calendar/data.rs); it was normalized from the
MIT-licensed [`skshetry/bscal`](https://github.com/skshetry/bscal) lookup table
at commit `ecdbd6925391c369497e27d7c9722e73f7ac77e1` (verified SHA-256:
`707cb62fa7df8f880d246c9d5ab8a313ac57385005a0e5222913c7d634f6c955`).

The conversion core exhaustively round-trips every supported BS date, rejects
invalid dates instead of normalizing them, and documents its supported range.
The independent-source checks and pinned-source audit are recorded in
[`docs/DATA_REVIEW.md`](docs/DATA_REVIEW.md).

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for setup, focused pull requests, and the
extra evidence required for calendar-data corrections. Community expectations
are in [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md); private vulnerability reporting
is described in [SECURITY.md](SECURITY.md).

## License

Patro is licensed under [Apache-2.0](LICENSE). The normalized MIT-licensed
calendar data retains its required attribution and notice in
[THIRD_PARTY.md](THIRD_PARTY.md).
