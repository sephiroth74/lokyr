# {{ The app's own panes alone, which a host's integration leaves out.
# Lokyr's shell integration for fish, which the terminal brings in through
# XDG_DATA_DIRS, whose folders' vendor_conf.d fish reads: the terminal's
# folder leaves XDG_DATA_DIRS first, which goes if the user had none, then,
# in an interactive fish before 4, which tells them itself, the marks of
# OSC 133 around each prompt, its input, a command's output and its exit
# status, and the folder of OSC 7.
# The user's files are never touched.

if set -q LOKYR_SHELL_INTEGRATION_XDG_DIR
    if set -q LOKYR_SHELL_INTEGRATION_XDG_UNSET
        # The user had none, which the terminal's folder and the defaults
        # stood for.
        set -e XDG_DATA_DIRS
        set -e LOKYR_SHELL_INTEGRATION_XDG_UNSET
    else if set -q XDG_DATA_DIRS
        set -l kept
        for dir in (string split : -- $XDG_DATA_DIRS)
            if test "$dir" != "$LOKYR_SHELL_INTEGRATION_XDG_DIR"
                set -a kept $dir
            end
        end
        if test (count $kept) -gt 0
            set -gx XDG_DATA_DIRS (string join : -- $kept)
        else
            set -e XDG_DATA_DIRS
        end
    end
    set -e LOKYR_SHELL_INTEGRATION_XDG_DIR
end
# The token of the terminal's own shell, which its marks tell, so that the
# terminal tells them from a program's output. It stays in the environment,
# so that a shell started again in this one's place, as by `exec fish`,
# tells it too.
if set -q LOKYR_SHELL_TOKEN[1]
    set -g __lokyr_token $LOKYR_SHELL_TOKEN
end
# }}

status is-interactive; or exit 0

# {{ The app's own panes alone, which a host's integration leaves out.
# At the first prompt, once the user's config has loaded, unless the user
# has an ssh of their own, which `functions -q` loads of their functions'
# folder: ssh, of the terminal's own TERM, which a host lacks until the
# terminal's terminfo entry is installed there, the session's TERM as the
# app tells it, of no connection, the terminal's own toward a host that
# holds the entry, or one that every host knows; the shell's own where the
# app tells none. Of a terminal for its input alone, as ssh asks the host
# for none otherwise.
function __lokyr_wrap_ssh --on-event fish_prompt
    functions -e __lokyr_wrap_ssh
    functions -q ssh; and return
    function ssh
        set -l lokyr (string replace -r '/[^/]*$' '' -- "$LOKYR_RESOURCES_DIR")/MacOS/lokyr
        set -l term $TERM
        if contains -- "$TERM" xterm-lokyr lokyr; and test -t 0; and set -q LOKYR_RESOURCES_DIR[1]; and test -x $lokyr
            set term ($lokyr +ssh-term -- $argv); or set term $TERM
            test -n "$term"; or set term $TERM
        end
        TERM=$term command ssh $argv
    end
end
# }}

# {{ The app's own panes alone, which a host's integration leaves out.
# fish 4 and later mark their prompts themselves, of no token: a note of it
# before each, which the terminal takes for the next prompt's start, and
# what shell it is.
if set -q __lokyr_token[1]; and test (string split . -- $version)[1] -ge 4
    function __lokyr_token_note --on-event fish_prompt
        printf '\e]133;E;lokyr_token=%s;pid=%s;shell=fish\a' $__lokyr_token $fish_pid
        printf '\e]133;T;lokyr_token=%s\a' $__lokyr_token
    end
end
# }}

# fish 4 and later tell the marks and the folder themselves.
if test (string split . -- $version)[1] -ge 4
    exit 0
end

# The token's option of each mark, of the terminal's own shell alone.
set -g __lokyr_told
set -q __lokyr_token[1]; and set __lokyr_told ";lokyr_token=$__lokyr_token"

# The folder, as a `file` URL of this machine.
function __lokyr_report_cwd
    printf '\e]7;file://%s%s\a' $hostname (string escape --style=url -- $PWD)
end

# The prompt's start announces that fish moves its cursor by the left and
# right arrows within the line, which a click in it sends; fish 4.1 and
# later announce the clicks themselves.
function __lokyr_prompt_start --on-event fish_prompt
    __lokyr_report_cwd
    printf '\e]133;A;cl=line%s\a' $__lokyr_told
end

function __lokyr_preexec --on-event fish_preexec
    printf '\e]133;C%s\a' $__lokyr_told
end

function __lokyr_postexec --on-event fish_postexec
    printf '\e]133;D;%d%s\a' $status $__lokyr_told
end

# At the first prompt, once the user's config has loaded: the input's mark
# after the user's own prompt.
function __lokyr_wrap_prompt --on-event fish_prompt
    functions -e __lokyr_wrap_prompt
    if functions -q fish_prompt; and not functions -q __lokyr_user_prompt
        functions -c fish_prompt __lokyr_user_prompt
        function fish_prompt
            __lokyr_user_prompt
            printf '\e]133;B%s\a' $__lokyr_told
        end
    end
end
