# Patro

> A polished dual Bikram Sambat and Gregorian calendar for Unix terminals and status bars.

Patro is a planned, offline-first command-line application that presents Bikram
Sambat (BS) and Gregorian (AD) dates together. Its two jobs are deliberately
small:

1. render a readable dual calendar in the terminal; and
2. provide stable output for desktop status bars.

Patro is in early implementation. The current bootstrap intentionally provides
only `--help` and `--version`; it does not yet render a calendar or status-bar
date. The commands and installation methods below describe the intended first
release.

Project documentation:

- [Product and engineering specification](docs/PRODUCT_SPEC.md)
- [Implementation roadmap](docs/IMPLEMENTATION_ROADMAP.md)

## Planned terminal experience

```text
  श्रावण २०८३ · Shrawan 2083                         Jul–Aug 2026

  SUN       MON       TUE       WED       THU       FRI       SAT
  ───────────────────────────────────────────────────────────────
   २४        २५        २६        २७       ●२८        २९        ३०
  Aug 09    Aug 10    Aug 11    Aug 12    Aug 13    Aug 14    Aug 15
```

BS dates are visually primary. Their corresponding Gregorian dates appear
directly underneath. The current date remains identifiable when color is
disabled.

## Planned commands

```console
# Current dual calendar
patro

# Explicit calendar command
patro cal

# A specific BS month
patro cal 2083 4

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

Patro will treat Waybar, Polybar, and i3blocks/i3bar as equal first-class
integrations.

### Waybar

Waybar uses a dedicated JSON output mode:

```jsonc
"custom/patro": {
  "exec": "patro status --output waybar",
  "return-type": "json",
  "interval": 60
}
```

### Polybar

Polybar consumes the default plain-text output:

```ini
[module/patro]
type = custom/script
exec = patro status
interval = 60
```

### i3blocks and i3bar

i3bar normally receives custom command output through i3blocks:

```ini
[patro]
command=patro status
interval=60
```

Patro does not need to own the entire i3bar streaming protocol. i3blocks keeps
Patro composable with network, battery, audio, and other blocks.

### tmux

```tmux
set -g status-right '#(patro status) | %H:%M'
```

### SketchyBar

The same plain output can be assigned to a SketchyBar label from a small plugin:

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

## Planned installation

The first public release will provide:

- archives for Linux x86_64 and aarch64;
- archives for macOS x86_64 and Apple Silicon;
- SHA-256 checksums;
- installation through Cargo; and
- source builds for other Unix-like systems supported by stable Rust.

Planned Cargo installation:

```console
cargo install --locked patro
```

Package-manager support such as Homebrew, AUR, and Nix will follow once release
artifacts and the CLI are stable. Patro will not claim an official package until
that package is maintained and tested.

## Data correctness

BS conversion requires a year-by-year table of month lengths. Existing open
source datasets are useful but do not agree in every historical row. Patro will
therefore publish:

- the exact source of every included year;
- the verified BS/AD anchor date;
- the inclusive supported BS and AD ranges;
- a machine-readable source dataset; and
- exhaustive conversion and continuity tests.

Correctness work is the first implementation milestone.

## Contributing

The calendar-data contract must be settled before conversion, rendering, or
status-bar patches can be accepted. Contribution instructions, issue templates,
a code of conduct, and a security policy will be added before the first public
release.

## License

The intended distribution license is Apache-2.0, subject to confirmation when
the calendar dataset is selected. Third-party calendar data will retain its
required attribution and license notices.
