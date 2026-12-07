# The removal of Lokyr's integration from a host, which the host's `sh`
# reads from the removal's connection: the terminal's terminfo entry of the
# user's own folders, the shells' files, fish's file, and the lines of the
# startup files that end with the mark of the lines that an install adds,
# each with the blank line that the install put before it, the user's
# other lines as they were. It tells what it did on its output, a line
# each, of words that the removal reads: `lokyr-remove <part> <what>
# [<file>]`, and `lokyr-remove done` at its end. The whole is read before
# anything runs, and no command reads its input, which is the script.

# Tells what the removal did of the part $1: $2, if any, and the file $3,
# if any.
lokyr_told() {
    printf 'lokyr-remove %s%s%s\n' "$1" "${2+ $2}" "${3+ $3}"
}

# Whether the readable file $1 holds a line that ends with the mark.
lokyr_marked() {
    [ -f "$1" ] || return 1
    while IFS= read -r lokyr_read || [ -n "$lokyr_read" ]; do
        case $lokyr_read in
            *"$lokyr_mark") return 0 ;;
        esac
    done <"$1"
    return 1
}

# Writes the file $1 without its marked lines, each with the blank line
# just before it, to its output.
lokyr_unmarked() {
    lokyr_blank=no
    while IFS= read -r lokyr_read || [ -n "$lokyr_read" ]; do
        case $lokyr_read in
            *"$lokyr_mark")
                lokyr_blank=no
                continue
                ;;
        esac
        [ "$lokyr_blank" = yes ] && printf '\n'
        if [ -z "$lokyr_read" ]; then
            lokyr_blank=yes
            continue
        fi
        lokyr_blank=no
        printf '%s\n' "$lokyr_read"
    done <"$1"
    [ "$lokyr_blank" = yes ] && printf '\n'
    return 0
}

# Takes the marked lines out of the startup file $2 of the shell $1, told
# where it held one: written in place, so that a file that is a link stays
# one and its mode and owner as they were, or removed where nothing else
# is left, as of a file that the install made, unless it is a link. A file
# that its user may not write is told and left as it is; one whose write
# failed is told of the part that holds its lines whole.
lokyr_unline() {
    case $2 in
        *"$lokyr_nl"*)
            lokyr_told "$1" unwritable
            return
            ;;
    esac
    [ -e "$2" ] || return
    if [ ! -r "$2" ]; then
        lokyr_told "$1" unwritable "$2"
        return
    fi
    lokyr_marked "$2" || return
    if [ ! -w "$2" ]; then
        lokyr_told "$1" unwritable "$2"
        return
    fi
    lokyr_part="$2.$$.part"
    if ! lokyr_unmarked "$2" 2>/dev/null >"$lokyr_part"; then
        rm -f "$lokyr_part" 2>/dev/null
        lokyr_told "$1" unwritable "$2"
        return
    fi
    if [ ! -s "$lokyr_part" ] && [ ! -L "$2" ]; then
        rm -f "$lokyr_part" 2>/dev/null
        if rm -f "$2" 2>/dev/null; then
            lokyr_told "$1" removed "$2"
        else
            lokyr_told "$1" unwritable "$2"
        fi
        return
    fi
    # In place; of a write that failed past the file's start, the whole
    # in its place all the same. Of neither, the file may be cut, as the
    # write emptied it first: its lines stay whole in the part, told.
    if cat "$lokyr_part" 2>/dev/null >"$2" || mv -f "$lokyr_part" "$2" 2>/dev/null; then
        lokyr_told "$1" removed "$2"
        rm -f "$lokyr_part" 2>/dev/null
    else
        lokyr_told "$1" cut "$lokyr_part"
    fi
}

# Removes the file $2 of the part $1, told where it was.
lokyr_unfile() {
    [ -e "$2" ] || [ -L "$2" ] || return 1
    if rm -f "$2" 2>/dev/null; then
        lokyr_told "$1" removed "$2"
    else
        lokyr_told "$1" failed "$2"
    fi
    return 0
}

lokyr_remove() {
    umask 077
    lokyr_mark='# lokyr-shell-integration'
    lokyr_nl='
'
    # A home that no absolute path names, or of a line feed: nothing of
    # the user's is found, and nothing taken away.
    case ${HOME-} in
        *"$lokyr_nl"*)
            lokyr_told home failed
            lokyr_told done
            return
            ;;
        /*) ;;
        *)
            lokyr_told home failed
            lokyr_told done
            return
            ;;
    esac

    # The entry, of each of its names, in the folders that `tic` writes
    # the user's into, of both their layouts: a letter, or its number in
    # hexadecimal, as macOS names them, each folder gone where it is left
    # empty, and ~/.terminfo too; then looked for, as the system may hold
    # one of its own.
    lokyr_removed=no
    lokyr_kept=no
    for lokyr_terminfo in "${TERMINFO-}" "$HOME/.terminfo"; do
        case $lokyr_terminfo in
            *"$lokyr_nl"*) continue ;;
            /*) ;;
            *) continue ;;
        esac
        for lokyr_entry in x/xterm-lokyr 78/xterm-lokyr l/lokyr 6c/lokyr; do
            lokyr_file=$lokyr_terminfo/$lokyr_entry
            [ -e "$lokyr_file" ] || [ -L "$lokyr_file" ] || continue
            if rm -f "$lokyr_file" 2>/dev/null; then
                lokyr_removed=yes
                rmdir "${lokyr_file%/*}" 2>/dev/null
            else
                lokyr_kept=yes
            fi
        done
    done
    rmdir "$HOME/.terminfo" 2>/dev/null
    if [ "$lokyr_kept" = yes ] || infocmp xterm-lokyr >/dev/null 2>&1; then
        lokyr_told entry kept
    elif [ "$lokyr_removed" = yes ]; then
        lokyr_told entry removed
    else
        lokyr_told entry absent
    fi

    # The lines of the startup files of zsh and bash, of every login file
    # of bash's, as the user may have made another since the install.
    lokyr_unline zsh "${ZDOTDIR:-$HOME}/.zshrc"
    for lokyr_name in .bashrc .bash_profile .bash_login .profile; do
        lokyr_unline bash "$HOME/$lokyr_name"
    done

    # The shells' files, in the user's data folder, and the folders that
    # the install made, where they are empty.
    lokyr_data=${XDG_DATA_HOME-}
    case $lokyr_data in
        /*) ;;
        *) lokyr_data=$HOME/.local/share ;;
    esac
    lokyr_folder=$lokyr_data/lokyr/shell-integration
    case $lokyr_folder in
        *"$lokyr_nl"*)
            lokyr_told files failed
            ;;
        *)
            lokyr_files=absent
            for lokyr_name in lokyr.zsh lokyr.bash; do
                lokyr_file=$lokyr_folder/$lokyr_name
                [ -e "$lokyr_file" ] || [ -L "$lokyr_file" ] || continue
                if rm -f "$lokyr_file" 2>/dev/null; then
                    [ "$lokyr_files" = absent ] && lokyr_files=removed
                else
                    lokyr_files=failed
                fi
            done
            rmdir "$lokyr_folder" 2>/dev/null && rmdir "$lokyr_data/lokyr" 2>/dev/null
            lokyr_told files "$lokyr_files" "$lokyr_folder"
            ;;
    esac

    # fish's file, of its config folder.
    lokyr_config=${XDG_CONFIG_HOME-}
    case $lokyr_config in
        /*) ;;
        *) lokyr_config=$HOME/.config ;;
    esac
    lokyr_fish=$lokyr_config/fish/conf.d/lokyr.fish
    case $lokyr_fish in
        *"$lokyr_nl"*) lokyr_told fish failed ;;
        *) lokyr_unfile fish "$lokyr_fish" ;;
    esac
    lokyr_told done
}

lokyr_remove </dev/null
