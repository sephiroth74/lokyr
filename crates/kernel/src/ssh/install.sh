# Lokyr's integration on a host, which the host's `sh` reads from the
# install's connection: the terminal's terminfo entry, which `tic`
# compiles, and the shells' integration, a file of zsh's and one of bash's
# in a folder of the user's alone, which a line of each shell's startup
# files loads, and fish's, a file of its conf.d, which it reads by itself.
# It tells what it did on its output, a line each, of words that the
# install reads: `lokyr-install <part> <what> [<file>]`, and
# `lokyr-install done` at its end. The whole is read before anything runs,
# and no command reads its input, which is the script.

# Tells what the install did of the part $1: $2, if any, and the file $3,
# if any.
lokyr_told() {
    printf 'lokyr-install %s%s%s\n' "$1" "${2+ $2}" "${3+ $3}"
}

# Writes its input whole as the file $1: into a file beside it, renamed
# over it, so that no shell reads half of it.
lokyr_write() {
    lokyr_part="$1.$$.part"
    if cat 2>/dev/null >"$lokyr_part" && mv -f "$lokyr_part" "$1" 2>/dev/null; then
        return 0
    fi
    rm -f "$lokyr_part" 2>/dev/null
    return 1
}

# The text $1 in single quotes, as a shell reads it back, its own quotes
# escaped.
lokyr_quoted() {
    lokyr_rest=$1
    lokyr_text=
    while :; do
        case $lokyr_rest in
            *\'*)
                lokyr_text="$lokyr_text${lokyr_rest%%\'*}'\\''"
                lokyr_rest=${lokyr_rest#*\'}
                ;;
            *) break ;;
        esac
    done
    printf "'%s%s'" "$lokyr_text" "$lokyr_rest"
}

# How a line names the file $1 of the integration's folder: of the home's
# variable where the folder is in the home, so that the line holds as the
# home moves.
lokyr_named() {
    lokyr_file=$lokyr_folder/$1
    case $lokyr_file in
        "$HOME"/*) printf '"$HOME"%s' "$(lokyr_quoted "${lokyr_file#"$HOME"}")" ;;
        *) lokyr_quoted "$lokyr_file" ;;
    esac
}

# Whether the readable file $1 holds the mark of the line that loads the
# integration.
lokyr_marked() {
    [ -f "$1" ] || return 1
    while IFS= read -r lokyr_read || [ -n "$lokyr_read" ]; do
        case $lokyr_read in
            *"$lokyr_mark"*) return 0 ;;
        esac
    done <"$1"
    return 1
}

# Adds the line $3 to the startup file $2 of the shell $1, at its end,
# once: a file that holds the line's mark keeps it as it is, and one not
# there is made. It is appended to, after a line feed where it holds text,
# so that a file that is a link stays one, and its other lines as they
# were.
lokyr_line() {
    case $2 in
        *"$lokyr_nl"*)
            lokyr_told "$1" unwritable
            return
            ;;
    esac
    if [ -e "$2" ] && [ ! -r "$2" ]; then
        lokyr_told "$1" unwritable "$2"
        return
    fi
    if lokyr_marked "$2"; then
        lokyr_told "$1" already "$2"
        return
    fi
    lokyr_before=
    [ -s "$2" ] && lokyr_before=$lokyr_nl
    if printf '%s%s\n' "$lokyr_before" "$3" 2>/dev/null >>"$2"; then
        lokyr_told "$1" added "$2"
    else
        lokyr_told "$1" unwritable "$2"
    fi
}

# Whether the host has the shell $1: of the commands' search, or as the
# user's login shell.
lokyr_has() {
    command -v "$1" >/dev/null 2>&1 && return 0
    case ${SHELL-} in
        */"$1" | "$1") return 0 ;;
    esac
    return 1
}

# A line that loads each shell's file, in its startup files, of the
# shells that the host has: zsh's .zshrc; bash's .bashrc, of its shells
# that are no login shell, and the login file that it reads, the first
# of its three that is there, an ssh session's shell being a login
# shell, where a line of bash alone loads it, as `sh` may read .profile
# too.
lokyr_lines() {
    if lokyr_has zsh; then
        lokyr_zsh=$(lokyr_named lokyr.zsh)
        lokyr_line zsh "${ZDOTDIR:-$HOME}/.zshrc" \
            "[ -r $lokyr_zsh ] && . $lokyr_zsh $lokyr_mark"
    else
        lokyr_told zsh absent
    fi
    if lokyr_has bash; then
        lokyr_bash=$(lokyr_named lokyr.bash)
        lokyr_load="[ -n \"\${BASH_VERSION-}\" ] && [ -r $lokyr_bash ] && . $lokyr_bash $lokyr_mark"
        lokyr_line bash "$HOME/.bashrc" "$lokyr_load"
        lokyr_login=$HOME/.bash_profile
        for lokyr_name in .bash_profile .bash_login .profile; do
            if [ -r "$HOME/$lokyr_name" ]; then
                lokyr_login=$HOME/$lokyr_name
                break
            fi
        done
        lokyr_line bash "$lokyr_login" "$lokyr_load"
    else
        lokyr_told bash absent
    fi
}

# fish's file, of the shells that the host has, in the conf.d of its
# config folder, which fish reads by itself: no line in the user's files.
# Written whole each time, of a config folder that an absolute path names,
# the user's own or the home's; one of a line feed not told.
lokyr_fish() {
    if ! lokyr_has fish; then
        lokyr_told fish absent
        return
    fi
    lokyr_config=${XDG_CONFIG_HOME-}
    lokyr_rooted=yes
    case $lokyr_config in
        /*) ;;
        *)
            lokyr_config=${HOME-}/.config
            case ${HOME-} in
                /*) ;;
                *) lokyr_rooted=no ;;
            esac
            ;;
    esac
    lokyr_conf=$lokyr_config/fish/conf.d
    case $lokyr_conf in
        *"$lokyr_nl"*)
            lokyr_told fish unwritable
            return
            ;;
    esac
    if [ "$lokyr_rooted" = yes ] && mkdir -p "$lokyr_conf" 2>/dev/null &&
        lokyr_write "$lokyr_conf/lokyr.fish" <<'LOKYR_FISH_END'
@FISH@
LOKYR_FISH_END
    then
        lokyr_told fish added "$lokyr_conf/lokyr.fish"
    else
        lokyr_told fish unwritable "$lokyr_conf/lokyr.fish"
    fi
}

lokyr_install() {
    umask 077
    lokyr_mark='# lokyr-shell-integration'
    lokyr_nl='
'
    # The terminal's entry, of its extended capabilities, into the user's
    # own ~/.terminfo where the system's folder is not theirs, and looked
    # for after, as a `tic` that ends of 0 may have written nothing, of an
    # input that it did not take whole; where `tic` is not there or fails,
    # an entry that the host holds already counts.
    if tic -x - >/dev/null 2>&1 <<'LOKYR_TERMINFO_END' && infocmp xterm-lokyr >/dev/null 2>&1
@TERMINFO@
LOKYR_TERMINFO_END
    then
        lokyr_told entry installed
    elif infocmp xterm-lokyr >/dev/null 2>&1; then
        lokyr_told entry there
    else
        lokyr_told entry failed
    fi

    # The shells' files, in the user's data folder, which an absolute path
    # names, written whole each.
    lokyr_data=${XDG_DATA_HOME-}
    case $lokyr_data in
        /*) ;;
        *) lokyr_data=${HOME-}/.local/share ;;
    esac
    lokyr_folder=$lokyr_data/lokyr/shell-integration
    # A home that no absolute path names, or a folder of a line feed, which
    # no line of a startup file names: no file, nor the line feed told;
    # fish's file, of a folder of its own, all the same.
    case ${HOME-}$lokyr_folder in
        *"$lokyr_nl"*)
            lokyr_told files failed
            lokyr_fish
            lokyr_told done
            return
            ;;
    esac
    lokyr_files=written
    case ${HOME-} in
        /*) mkdir -p "$lokyr_folder" 2>/dev/null || lokyr_files=failed ;;
        *) lokyr_files=failed ;;
    esac
    if [ "$lokyr_files" = written ] && ! lokyr_write "$lokyr_folder/lokyr.zsh" <<'LOKYR_ZSH_END'
@ZSH@
LOKYR_ZSH_END
    then
        lokyr_files=failed
    fi
    if [ "$lokyr_files" = written ] && ! lokyr_write "$lokyr_folder/lokyr.bash" <<'LOKYR_BASH_END'
@BASH@
LOKYR_BASH_END
    then
        lokyr_files=failed
    fi
    lokyr_told files "$lokyr_files" "$lokyr_folder"
    if [ "$lokyr_files" = written ]; then
        lokyr_lines
    fi
    lokyr_fish
    lokyr_told done
}

lokyr_install </dev/null
