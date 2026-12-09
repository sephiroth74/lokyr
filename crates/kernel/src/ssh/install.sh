# Lokyr's integration on a host, which the host's `sh` reads from the
# install's connection: the terminal's terminfo entry, which `tic`
# compiles, and the shells' integration, a file of zsh's and one of bash's
# in a folder of the user's alone, which a line of each shell's startup
# files loads, and fish's, a file of its conf.d, which it reads by itself.
# It tells what it did on its output, a line each, after an empty one, of
# words that the install reads: `lokyr-install <part> <what> [<file>]`, and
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

# Whether the line $1 ends with the mark of the lines that load the
# integration, before a carriage return where it has one, as a file of
# another system's line ends holds it.
lokyr_ends_marked() {
    case $1 in
        *"$lokyr_mark" | *"$lokyr_mark$lokyr_cr") return 0 ;;
    esac
    return 1
}

# Whether the readable file $1 holds a line that ends with the mark.
lokyr_marked() {
    [ -f "$1" ] || return 1
    while IFS= read -r lokyr_read || [ -n "$lokyr_read" ]; do
        lokyr_ends_marked "$lokyr_read" && return 0
    done <"$1"
    return 1
}

# Whether the readable file $1 holds the line $2, before a carriage return
# where it has one.
lokyr_holds() {
    [ -f "$1" ] || return 1
    while IFS= read -r lokyr_read || [ -n "$lokyr_read" ]; do
        case $lokyr_read in
            "$2" | "$2$lokyr_cr") return 0 ;;
        esac
    done <"$1"
    return 1
}

# Writes the file $1 to its output, its first marked line as the line $2,
# of the carriage return that it had, and its other marked lines left out.
lokyr_replaced() {
    lokyr_put=no
    while IFS= read -r lokyr_read || [ -n "$lokyr_read" ]; do
        if lokyr_ends_marked "$lokyr_read"; then
            [ "$lokyr_put" = yes ] && continue
            lokyr_put=yes
            case $lokyr_read in
                *"$lokyr_cr") printf '%s%s\n' "$2" "$lokyr_cr" ;;
                *) printf '%s\n' "$2" ;;
            esac
            continue
        fi
        printf '%s\n' "$lokyr_read"
    done <"$1"
}

# Puts the line $3 in place of the marked lines of the startup file $2 of
# the shell $1, an earlier install's of another form: written in place, so
# that a file that is a link stays one, and its mode and owner as they
# were; of a write that failed past the file's start, the whole in its
# place, as a file that is no link. Of neither, the part beside it holds
# the file whole, told as the file that cannot be written.
lokyr_update() {
    if [ ! -w "$2" ]; then
        lokyr_told "$1" unwritable "$2"
        return
    fi
    lokyr_part="$2.$$.part"
    if ! lokyr_replaced "$2" "$3" 2>/dev/null >"$lokyr_part"; then
        rm -f "$lokyr_part" 2>/dev/null
        lokyr_told "$1" unwritable "$2"
        return
    fi
    if cat "$lokyr_part" 2>/dev/null >"$2" ||
        { [ ! -L "$2" ] && mv -f "$lokyr_part" "$2" 2>/dev/null; }; then
        rm -f "$lokyr_part" 2>/dev/null
        lokyr_told "$1" updated "$2"
    else
        lokyr_told "$1" unwritable "$2"
    fi
}

# Adds the line $3 to the startup file $2 of the shell $1, at its end,
# once: a file that holds it keeps it as it is, one whose marked line is
# an earlier install's of another form takes it in that line's place, and
# one not there is made, of a first line that tells it, so that a removal
# takes away the files that the install made alone. It is appended to,
# after a line feed where it holds text, so that a file that is a link
# stays one, and its other lines as they were.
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
    if lokyr_holds "$2" "$3"; then
        lokyr_told "$1" already "$2"
        return
    fi
    if lokyr_marked "$2"; then
        lokyr_update "$1" "$2" "$3"
        return
    fi
    lokyr_before=
    if [ -s "$2" ]; then
        lokyr_before=$lokyr_nl
    elif [ ! -e "$2" ] && [ ! -L "$2" ]; then
        lokyr_before=$lokyr_made$lokyr_nl
    fi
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

# The folder of zsh's startup files, as zsh's own startup names it, as a
# `.zshenv` that sets ZDOTDIR does: asked of zsh where the host has it, of
# an absolute path that it tells on a line of its own, between its marks,
# past whatever its startup prints; the folder of `sh`'s environment
# otherwise.
lokyr_zsh_folder() {
    lokyr_zsh_program=zsh
    if ! command -v zsh >/dev/null 2>&1; then
        case ${SHELL-} in
            */zsh) lokyr_zsh_program=$SHELL ;;
            *) lokyr_zsh_program= ;;
        esac
    fi
    lokyr_zdot=
    if [ -n "$lokyr_zsh_program" ]; then
        lokyr_said=$("$lokyr_zsh_program" -c \
            'printf "\nlokyr-zdotdir:%s:lokyr-zdotdir\n" "${ZDOTDIR:-$HOME}"' \
            2>/dev/null </dev/null)
        while IFS= read -r lokyr_read; do
            case $lokyr_read in
                lokyr-zdotdir:/*:lokyr-zdotdir)
                    lokyr_zdot=${lokyr_read#lokyr-zdotdir:}
                    lokyr_zdot=${lokyr_zdot%:lokyr-zdotdir}
                    ;;
            esac
        done <<LOKYR_SAID_END
$lokyr_said
LOKYR_SAID_END
    fi
    [ -n "$lokyr_zdot" ] || lokyr_zdot=${ZDOTDIR:-$HOME}
    printf '%s' "$lokyr_zdot"
}

# A line that loads each shell's file, in its startup files, of the
# shells that the host has: zsh's .zshrc, in zsh's own folder; bash's
# .bashrc, of its shells that are no login shell, and the login file that
# it reads, the first of its three that is there, an ssh session's shell
# being a login shell, where a line of bash alone loads it, as `sh` may
# read .profile too. Each line ends of status 0 where it loads nothing,
# as a startup file read by `sh -e` goes on past it.
lokyr_lines() {
    if lokyr_has zsh; then
        lokyr_zsh=$(lokyr_named lokyr.zsh)
        lokyr_line zsh "$(lokyr_zsh_folder)/.zshrc" \
            "if [ -r $lokyr_zsh ]; then . $lokyr_zsh; fi $lokyr_mark"
    else
        lokyr_told zsh absent
    fi
    if lokyr_has bash; then
        lokyr_bash=$(lokyr_named lokyr.bash)
        lokyr_load="if [ -n \"\${BASH_VERSION-}\" ] && [ -r $lokyr_bash ]; then . $lokyr_bash; fi $lokyr_mark"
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

# Whether the file $1 is one of Lokyr's own, which an install wrote: of a
# first line that begins with the mark, or of fish's file's first line of
# an earlier install, which had no mark.
lokyr_ours() {
    [ -f "$1" ] && [ -r "$1" ] || return 1
    IFS= read -r lokyr_read <"$1" || [ -n "$lokyr_read" ] || return 1
    case $lokyr_read in
        "$lokyr_mark"*) return 0 ;;
        "$lokyr_fish_before") return 0 ;;
    esac
    return 1
}

# fish's file, of the shells that the host has, in the conf.d of its
# config folder, which fish reads by itself: no line in the user's files.
# Written whole each time, of a config folder that an absolute path names,
# the user's own or the home's; one of a line feed not told. A file of
# that name that is not Lokyr's own, the user's, is told and left as it
# is.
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
    if { [ -e "$lokyr_conf/lokyr.fish" ] || [ -L "$lokyr_conf/lokyr.fish" ]; } &&
        ! lokyr_ours "$lokyr_conf/lokyr.fish"; then
        lokyr_told fish theirs "$lokyr_conf/lokyr.fish"
        return
    fi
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
    # A line of its own for the first report, past what a startup file of
    # the login shell that runs `sh` may print of no line feed.
    printf '\n'
    umask 077
    lokyr_mark='# lokyr-shell-integration'
    lokyr_made="$lokyr_mark made this file"
    lokyr_fish_before="# Lokyr's shell integration for fish on a host, which Lokyr's install put"
    lokyr_nl='
'
    lokyr_cr=$(printf '\r')
    # The terminal's entry, of its extended capabilities, into the folder
    # that TERMINFO names, or the user's own ~/.terminfo, whoever runs it,
    # as root's `tic` writes the system's folder otherwise, where no
    # removal looks; looked for after, as a `tic` that ends of 0 may have
    # written nothing, of an input that it did not take whole; where `tic`
    # is not there or fails, an entry that the host holds already counts.
    lokyr_terminfo=${TERMINFO-}
    case $lokyr_terminfo in
        /*) ;;
        *)
            case ${HOME-} in
                /*) lokyr_terminfo=$HOME/.terminfo ;;
                *) lokyr_terminfo= ;;
            esac
            ;;
    esac
    if (
        if [ -n "$lokyr_terminfo" ]; then
            TERMINFO=$lokyr_terminfo
            export TERMINFO
        fi
        tic -x -
    ) >/dev/null 2>&1 <<'LOKYR_TERMINFO_END' && infocmp xterm-lokyr >/dev/null 2>&1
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
