# {{ The app's own panes alone, which a host's integration leaves out.
# Lokyr's shell integration for bash, which the terminal brings in through
# ENV, this file, of a bash started in POSIX mode, which reads ENV alone:
# POSIX mode is turned off, with what it turned on, and the files that bash
# would have read are read, then the integration loads: the marks of OSC
# 133 around each prompt, its input, a command's output and its exit
# status, and the folder of OSC 7. The user's files are never touched. From
# bash 4.4, a command's output is marked from PS0, of no trap, so that the
# user's own DEBUG trap stays theirs; an older bash, as macOS's own, 3.2,
# which a user's file may load, marks it from a DEBUG trap, unless the
# user has one, which keeps `$_`.

# The token of the terminal's own shell, which its marks tell, so that the
# terminal tells them from a program's output. It stays in the environment,
# so that a shell started again in this one's place, as by `exec bash`,
# tells it too.
if [ -n "${LOKYR_SHELL_TOKEN-}" ]; then
    _lokyr_token="$LOKYR_SHELL_TOKEN"
    builtin export -n _lokyr_token 2>/dev/null
fi

if [ -n "${LOKYR_BASH_INJECT-}" ]; then
    builtin unset LOKYR_BASH_INJECT ENV
    if [ -n "${LOKYR_BASH_ENV+X}" ]; then
        builtin export ENV="$LOKYR_BASH_ENV"
        builtin unset LOKYR_BASH_ENV
    fi
    builtin set +o posix
    # POSIX mode turns `inherit_errexit` on, and leaving it does not turn it
    # off; bash before 4.4 has none.
    builtin shopt -u inherit_errexit 2>/dev/null
    # POSIX mode names the history's file `.sh_history`: bash's own again,
    # where the environment named none, before the user's files, which may
    # name another, and before bash reads it, past them.
    if [ -n "${LOKYR_BASH_HISTFILE+X}" ]; then
        builtin unset LOKYR_BASH_HISTFILE
        HISTFILE="$HOME/.bash_history"
    fi
    # While the user's files load, a host's integration that a line of
    # theirs loads steps aside, as on a Mac that is its own host: this one
    # loads after them, of the app's own commands.
    _lokyr_injecting=1
    if builtin shopt -q login_shell; then
        [ -r /etc/profile ] && builtin source /etc/profile
        for _lokyr_file in "$HOME/.bash_profile" "$HOME/.bash_login" "$HOME/.profile"; do
            if [ -r "$_lokyr_file" ]; then
                builtin source "$_lokyr_file"
                break
            fi
        done
    elif [ -r "$HOME/.bashrc" ]; then
        builtin source "$HOME/.bashrc"
    fi
    builtin unset _lokyr_file _lokyr_injecting
fi
# }}

if [[ $- == *i* && -z "${_lokyr_integration-}" ]]; then
    _lokyr_integration=1
    # The token's option of each mark, of the terminal's own shell alone.
    _lokyr_told="${_lokyr_token:+;lokyr_token=$_lokyr_token}"
    # Whether a command ran since the last prompt, which PS0 sets as bash
    # shows it, once it has read a command and before it runs it: never for
    # an empty line, nor for a key's command of `bind -x`, as fzf's.
    _lokyr_running=0
    # Whether the prompt has been drawn, past which the next command is the
    # user's, for the DEBUG trap of a bash before 4.4.
    _lokyr_at_prompt=0
    # Whether this bash shows PS0, of 4.4 or later.
    _lokyr_ps0=0
    # Whether the DEBUG trap of a bash before 4.4 is the integration's.
    _lokyr_trapped=0
    # Whether the first command past the startup files has come, of a
    # bash before 4.4.
    _lokyr_started=0
    # Whether the prompt's first command ran at this prompt.
    _lokyr_began=0
    # Whether this bash runs every entry of an array of the prompt's
    # commands, of 5.1 or later.
    _lokyr_arrays=0
    if ((BASH_VERSINFO[0] > 4 || (BASH_VERSINFO[0] == 4 && BASH_VERSINFO[1] >= 4))); then
        _lokyr_ps0=1
    fi
    if ((BASH_VERSINFO[0] > 5 || (BASH_VERSINFO[0] == 5 && BASH_VERSINFO[1] >= 1))); then
        _lokyr_arrays=1
    fi

    # The folder, as a `file` URL of this machine, its bytes but letters,
    # digits and `/._~-` escaped.
    _lokyr_report_cwd() {
        builtin local LC_ALL=C url="" byte hex i
        for ((i = 0; i < ${#PWD}; i++)); do
            byte="${PWD:i:1}"
            case "$byte" in
                [A-Za-z0-9/._~-]) url+="$byte" ;;
                *)
                    # bash 3.2 takes a byte past ASCII for a negative number.
                    builtin printf -v hex '%d' "'$byte"
                    builtin printf -v hex '%%%02X' "$((hex & 255))"
                    url+="$hex"
                    ;;
            esac
        done
        builtin printf '\e]7;file://%s%s\a' "$HOSTNAME" "$url"
    }

    # {{ The app's own panes alone, which a host's integration leaves out.
    # What the shell notes of itself before each prompt, of its token: its
    # process, and, where they changed since its last note, whether Escape
    # alone does nothing at its prompt but wait for the next key, as in
    # emacs's keys, the file of its history and the folders of its programs,
    # their bytes but letters, digits and `/._~:-` escaped. Its process alone
    # gives its last note back, as after another shell that it started.
    _lokyr_noted=""
    _lokyr_note() {
        [ -n "${_lokyr_token-}" ] || builtin return 0
        builtin local LC_ALL=C escape="" now told="" name value plain hex
        builtin shopt -qo vi || escape=";idle_escape=1"
        now="$escape|${HISTFILE-}|${PATH-}"
        if [ "$now" != "$_lokyr_noted" ]; then
            _lokyr_noted="$now"
            told=";shell=bash$escape"
            for name in histfile path; do
                value="${PATH-}"
                [ "$name" = path ] || value="${HISTFILE-}"
                told+=";${name}_url="
                # What needs no escape at once, then the byte after it.
                while plain="${value%%[!A-Za-z0-9/._~:-]*}" && [ "$plain" != "$value" ]; do
                    value="${value:${#plain}}"
                    builtin printf -v hex '%d' "'${value:0:1}"
                    builtin printf -v hex '%%%02X' "$((hex & 255))"
                    told+="$plain$hex"
                    value="${value:1}"
                done
                told+="$value"
            done
        fi
        builtin printf '\e]133;E%s;pid=%s%s\a' "$_lokyr_told" "$$" "$told"
    }
    # }}

    # A copy of one of the prompt's commands that the user's commands
    # hold, of a file or a tool that put its own around them: it passes
    # the status on.
    _lokyr_inert() {
        builtin return $?
    }

    # The prompt's commands at their edges, around the user's, of lines
    # apart, so that a comment that ends the user's takes none of them.
    # Where a file read after this one, or a tool's init, moved them, as
    # `PROMPT_COMMAND="tool;$PROMPT_COMMAND"` does, they go back to the
    # edges: an entry of one of them alone goes, and the copies that the
    # user's commands hold are named `_lokyr_inert`, so that no command of
    # theirs changes. Of bash 5.1, which runs each entry of an array, an
    # array whose first entry begins with the prompt's first command and
    # whose last is the prompt's last: a file that sets the prompt's
    # commands anew, as `PROMPT_COMMAND="history -a"` in a login file read
    # after `.bashrc` does, sets the first entry alone, the user's commands
    # that it held with the first of the prompt's, and the last stays, to
    # put them back at the next prompt. Of no commands of the user's, the
    # first entry is the prompt's first command alone, so that a file that
    # appends its own to it, as `PROMPT_COMMAND="$PROMPT_COMMAND; cmd"`,
    # `+="; cmd"` or `${PROMPT_COMMAND:+$PROMPT_COMMAND; }cmd` do, makes a
    # command that runs, which the next prompt puts on a line of its own.
    # bash-preexec keeps its own first
    # and last commands at the edges as each prompt comes: they stay
    # outside, its first, which keeps the status, before the prompt's first
    # command, and its last after the prompt's last.
    _lokyr_edges() {
        builtin local start=_lokyr_prompt_start end=_lokyr_prompt_end nl=$'\n'
        builtin local first=__bp_precmd_invoke_cmd last=__bp_interactive_mode
        builtin local head="" tail=""
        if [ "$_lokyr_arrays" = 1 ]; then
            builtin local -a all entries
            builtin local entry rest
            # An array's entries, of none where it is not set, as `set -u`
            # takes its count for an error.
            if [ -n "${PROMPT_COMMAND[*]+x}" ] && [[ "${PROMPT_COMMAND@a}" == *a* ]]; then
                all=("${PROMPT_COMMAND[@]}")
            else
                all=("${PROMPT_COMMAND-}")
            fi
            if ((${#all[@]} > 1)) && [[ "${all[${#all[@]}-1]}" == "$last" ]]; then
                tail="$last"
                all=("${all[@]:0:${#all[@]}-1}")
            fi
            head="${all[0]%%"$nl"*}"
            if [[ "$head" == "$first" || "$head" == "$first "* ]]; then
                all[0]="${all[0]#"$head"}"
                all[0]="${all[0]#"$nl"}"
            else
                head=""
            fi
            # What follows the prompt's first command in the first entry,
            # of no blanks before it: of a `;`, a command that a file
            # appended to it.
            rest="${all[0]#"$start"}"
            rest="${rest#"${rest%%[![:space:]]*}"}"
            if ((${#all[@]} > 1)) && [[ ("${all[0]}" == "$start" || "${all[0]}" == "$start$nl"*) &&
                "$rest" != ";"* && "${all[${#all[@]}-1]}" == "$end" ]]; then
                entries=("${all[0]#"$start"}" "${all[@]:1:${#all[@]}-2}")
                [[ "${entries[*]}" == *_lokyr_prompt_[se]* ]] || builtin return 0
            fi
            entries=()
            for entry in "${all[@]}"; do
                [[ "$entry" == "$start" || "$entry" == "$end" ]] && continue
                # The prompt's first command that a file appended its own
                # to, of a `;`: its own alone.
                rest="${entry#"$start"}"
                rest="${rest#"${rest%%[![:space:]]*}"}"
                if [[ "$rest" != "$entry" && "$rest" == ";"* ]]; then
                    entry="${rest#;}"
                    entry="${entry#"${entry%%[![:space:]]*}"}"
                fi
                entry="${entry#"$start$nl"}"
                entry="${entry//"$start"/_lokyr_inert}"
                entries+=("${entry//"$end"/_lokyr_inert}")
            done
            ((${#entries[@]} > 0)) || entries=("")
            PROMPT_COMMAND=("${head:+$head$nl}$start${entries[0]:+$nl${entries[0]}}" "${entries[@]:1}"
                "$end" ${tail:+"$tail"})
        else
            builtin local text="${PROMPT_COMMAND-}" inner
            if [[ "$text" == *"$nl$last" ]]; then
                tail="$nl$last"
                text="${text%"$tail"}"
            fi
            head="${text%%"$nl"*}"
            if [[ "$head" != "$text" ]] && [[ "$head" == "$first" || "$head" == "$first "* ]]; then
                text="${text#"$head$nl"}"
                head="$head$nl"
            else
                head=""
            fi
            inner="${text#"$start$nl"}"
            if [[ "$inner" != "$text" && "$inner" == *"$nl$end" ]]; then
                inner="${inner%"$nl$end"}"
                [[ "$inner" == *_lokyr_prompt_[se]* ]] || builtin return 0
            fi
            text="${text#"$start$nl"}"
            text="${text%"$nl$end"}"
            text="${text//"$start"/_lokyr_inert}"
            text="${text//"$end"/_lokyr_inert}"
            PROMPT_COMMAND="$head$start$nl$text$nl$end$tail"
        fi
    }

    # First of the prompt's commands: the last command's end, of its
    # status, and the folder; the status kept for the user's commands.
    _lokyr_prompt_start() {
        builtin local ret=$?
        _lokyr_at_prompt=0
        if [ "$_lokyr_running" = 1 ]; then
            builtin printf '\e]133;D;%s%s\a' "$ret" "$_lokyr_told"
            _lokyr_running=0
        fi
        _lokyr_report_cwd
        # {{ The app's own panes alone, which a host's integration leaves out.
        _lokyr_note
        # }}
        _lokyr_began=1
        builtin return $ret
    }

    # Last of the prompt's commands: the prompt's marks in PS1, and the
    # output's at PS0's end, which the user's commands may have set anew.
    # Where the output's mark comes, the prompt's start announces that
    # readline moves its cursor by the left and right arrows within the
    # line, which a click in it sends: of no mark, the terminal could not
    # tell the command's run from its line, and would send a program the
    # arrows. It tells too that readline draws the prompt's last line alone
    # again of a new size, `redraw=last`, so that the terminal keeps the
    # lines above it; and PS2 where it starts, `P;k=s`, as readline draws it
    # alone, with the line typed after it, once a command's first lines are
    # entered. The output's mark sets `_lokyr_running` as PS0 shows,
    # of an arithmetic expansion in a substring of no length, which shows
    # nothing; without `promptvars`, PS0 would show it as it is, and has
    # none. Of a bash before 4.4, the prompt tells that it is drawn the
    # same way, so that a command of the prompt's after this one is not
    # taken for the user's.
    _lokyr_prompt_end() {
        builtin local ret=$?
        builtin local clicks='\[\e]133;A;cl=line;redraw=last'"$_lokyr_told"'\a\]'
        builtin local plain='\[\e]133;A;redraw=last'"$_lokyr_told"'\a\]'
        builtin local input='\[\e]133;B'"$_lokyr_told"'\a\]' start
        builtin local drawn='${_lokyr_running:0:$((_lokyr_at_prompt = 1, 0))}'
        if { [ "$_lokyr_ps0" = 1 ] && builtin shopt -q promptvars; } ||
            [ "$_lokyr_trapped" = 1 ]; then
            start="$clicks"
        else
            start="$plain"
        fi
        PS1="${PS1-}"
        PS1="${PS1//"$drawn"/}"
        PS1="${PS1//"$clicks"/}"
        PS1="${PS1//"$plain"/}"
        PS1="${PS1//"$input"/}"
        if [ "$_lokyr_trapped" = 1 ] && builtin shopt -q promptvars; then
            start="$drawn$start"
        fi
        PS1="${start}${PS1}${input}"
        builtin local secondary='\[\e]133;P;k=s'"$_lokyr_told"'\a\]'
        PS2="${PS2-}"
        PS2="$secondary${PS2//"$secondary"/}"
        if [ "$_lokyr_ps0" = 1 ]; then
            builtin local output='${_lokyr_running:0:$((_lokyr_running = 1, 0))}\e]133;C'"$_lokyr_told"'\a'
            # PS0, which bash leaves unset, of a default, as `set -u` takes
            # an unset variable's substitution for an error.
            builtin local ps0="${PS0-}"
            PS0="${ps0//"$output"/}"
            if builtin shopt -q promptvars; then
                PS0+="$output"
            fi
        fi
        if [ "$_lokyr_trapped" = 0 ] || ! builtin shopt -q promptvars; then
            _lokyr_at_prompt=1
        fi
        # The folder, where the prompt's first command did not run, as of
        # the commands that a file set anew, until they are put back.
        [ "$_lokyr_began" = 1 ] || _lokyr_report_cwd
        _lokyr_began=0
        _lokyr_edges
        # bash-preexec's DEBUG trap takes the next command for the user's
        # once its last command of the prompt's has told it that the prompt
        # is drawn; its install, at the first prompt, tells it at once, and
        # this command, which may come after it then, would use that up:
        # told again, so that the user's command is the next.
        if [[ "${PROMPT_COMMAND[*]-}" == *__bp_interactive_mode* ]] &&
            builtin declare -F __bp_interactive_mode >/dev/null; then
            __bp_interactive_mode force
        fi
        builtin return $ret
    }

    # Of a bash before 4.4, of the first command at the top level, past the
    # startup files, whose commands run of `source` in FUNCNAME as bash
    # reads them: the first prompt's, or the user's first where the prompt
    # has no commands. Where a file read after this one put its own in
    # place of the prompt's commands, as `PROMPT_COMMAND="history -a"` in a
    # login file after `.bashrc` does, they go back around them, and run
    # for this prompt now. Of status 0 where it came.
    _lokyr_first_prompt() {
        [ "$_lokyr_started" = 0 ] || builtin return 1
        [[ " ${FUNCNAME[*]} " != *" source "* ]] || builtin return 1
        _lokyr_started=1
        if [[ "${PROMPT_COMMAND[*]-}" == *_lokyr_prompt_end* ]]; then
            _lokyr_edges
        else
            _lokyr_edges
            _lokyr_prompt_start
            _lokyr_prompt_end
        fi
        builtin return 0
    }

    # Before each simple command, of a bash before 4.4: the first after the
    # prompt is the user's, whose output's mark comes, but a key's command
    # of `bind -x`, which runs at the prompt, of `READLINE_LINE`, and the
    # first command past the startup files, which `_lokyr_first_prompt`
    # takes. It ends of the `$_` that it was given, which the trap's
    # command passes on, so that `$_` stays the last argument of the
    # user's command before.
    _lokyr_debug() {
        if _lokyr_first_prompt; then
            :
        elif [ -z "${READLINE_LINE+x}" ] && [ "$_lokyr_at_prompt" = 1 ] &&
            [[ "$BASH_COMMAND" != _lokyr_prompt_* ]]; then
            _lokyr_at_prompt=0
            _lokyr_running=1
            builtin printf '\e]133;C%s\a' "$_lokyr_told"
        fi
        : "$1"
    }

    _lokyr_edges
    if [ "$_lokyr_ps0" = 0 ] && [ -z "$(builtin trap -p DEBUG)" ]; then
        builtin trap '_lokyr_debug "$_"' DEBUG
        _lokyr_trapped=1
    fi

    # {{ The app's own panes alone, which a host's integration leaves out.
    # ssh, of the terminal's own TERM, which a host lacks until the
    # terminal's terminfo entry is installed there: the session's TERM as
    # the app tells it, of no connection, the terminal's own toward a host
    # that holds the entry, or one that every host knows; the shell's own
    # where the app tells none. Of a terminal for its input alone, as ssh
    # asks the host for none otherwise. A user's own function stays
    # theirs; an alias of theirs runs as they wrote it, and the ssh that it
    # calls is this one.
    # The name comes after `function`, which no alias expands.
    if ! builtin declare -F ssh >/dev/null; then
        function ssh {
            builtin local lokyr="${LOKYR_RESOURCES_DIR-}" term="${TERM-}"
            lokyr="${lokyr%/*}/MacOS/lokyr"
            if [[ ( "${TERM-}" == xterm-lokyr || "${TERM-}" == lokyr ) && -t 0 &&
                -n "${LOKYR_RESOURCES_DIR-}" && -x "$lokyr" ]]; then
                term="$("$lokyr" +ssh-term -- "$@")" && [ -n "$term" ] || term="${TERM-}"
            fi
            TERM="$term" command ssh "$@"
        }
    fi
    # }}
fi
