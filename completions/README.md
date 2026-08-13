# Shell completions

The release archive ships Bash (`patro.bash`), Fish (`patro.fish`), and Zsh
(`_patro`) completions for the current CLI surface.

Source the Bash or Fish file from the shell's completion directory. Put `_patro`
on Zsh's `fpath` before calling `compinit`. Package maintainers may install
these files in their distribution's normal completion locations.

Update these assets whenever `patro --help` changes, then run
`./scripts/check-release-assets.sh`.
