_patro() {
    local cur prev command
    cur="${COMP_WORDS[COMP_CWORD]}"
    prev="${COMP_WORDS[COMP_CWORD - 1]}"
    command="${COMP_WORDS[1]}"

    case "${prev}" in
        --color)
            COMPREPLY=( $(compgen -W 'auto always never' -- "${cur}") )
            return 0
            ;;
        --digits)
            COMPREPLY=( $(compgen -W 'devanagari latin' -- "${cur}") )
            return 0
            ;;
        --output)
            COMPREPLY=( $(compgen -W 'text waybar' -- "${cur}") )
            return 0
            ;;
    esac

    if [ "${COMP_CWORD}" -eq 1 ]; then
        COMPREPLY=( $(compgen -W 'today cal status --color --digits --help --version' -- "${cur}") )
        return 0
    fi

    case "${command}" in
        today)
            COMPREPLY=( $(compgen -W '--date --color --digits --help' -- "${cur}") )
            ;;
        cal)
            COMPREPLY=( $(compgen -W '--compact --interactive --width --today --color --digits --help' -- "${cur}") )
            ;;
        status)
            COMPREPLY=( $(compgen -W '--output --color --digits --help' -- "${cur}") )
            ;;
    esac
}

complete -F _patro patro
