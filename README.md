# Patro

A polished dual Bikram Sambat (BS) and Gregorian (AD) calendar for Unix
terminals and status bars.

## Install

Patro requires stable Rust. Clone the repository, then install it:

```sh
git clone https://github.com/notashwinii/patro.git
cd patro
cargo install --path . --locked
```

Make sure Cargo's bin directory is on your `PATH`:

```sh
export PATH="$HOME/.cargo/bin:$PATH"
```

Add that line to your shell configuration (such as `~/.zshrc`) to keep it for
future terminals.

## Use

```sh
patro                                  # current dual calendar
patro today                            # concise dual-date summary
patro cal 2083 4 --width 45            # a specific BS month
patro cal --interactive                # browse months in the terminal
patro status                           # plain status-bar text
patro status --output waybar           # Waybar JSON
```

BS dates use Devanagari digits by default. Use `--digits latin` if your font
does not support them. The calendar uses wide output at 71+ columns and a fitted
compact grid from 45 through 70 columns.

## Interactive browsing

Use `patro cal --interactive` in a terminal to browse without printing a new
calendar for every month. It opens an alternate screen and restores your shell
when you quit.

| Key | Action |
| --- | --- |
| Left arrow or `h` | Previous BS month |
| Right arrow or `l` | Next BS month |
| `t` | Return to the current month |
| `q`, Esc, or Ctrl-C | Quit |

Interactive browsing requires terminal input and output. It responds to live
terminal resizes, so use the terminal's resize control rather than `--width`.

## Status bars

Copy ready-made examples for Waybar, Polybar, i3blocks/i3bar, tmux, and
SketchyBar from [`integrations/`](integrations). They all call `patro` from
your `PATH`; no machine-specific path is needed.

## Data and project docs

Patro works offline and supports BS 1970–2100. Its calendar data is tested
against every supported date and has documented provenance in
[`docs/DATA_REVIEW.md`](docs/DATA_REVIEW.md).

- [Product specification](docs/PRODUCT_SPEC.md)
- [Release guide](docs/RELEASING.md)
- [Contributing](CONTRIBUTING.md)
- [License](LICENSE) and [third-party notices](THIRD_PARTY.md)
