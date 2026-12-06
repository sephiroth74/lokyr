# Lokyr's shell integration for bash on a host, which Lokyr's install put
# there and a line of the user's .bashrc and of their login file loads:
# the marks of OSC 133 around each prompt, its input, a command's output
# and its exit status, and the folder of OSC 7, of the host's name. In an
# interactive shell of a terminal alone, of none that `dumb` or `linux`
# names, which tell no marks; once a shell, whatever loads it again, and
# none where Lokyr's own integration loads, as on a Mac that is its own
# host, which reads the user's files first. From bash 4.4, a command's
# output is marked from PS0, of no trap, so that the user's own DEBUG trap
# stays theirs; an older bash marks it from a DEBUG trap, unless the user
# has one, which keeps `$_`.

# A terminal that tells marks; that the shell is an interactive one, the
# integration's own first line checks.
[[ -n "${TERM-}" && "$TERM" != dumb && "$TERM" != linux ]] || builtin return 0
[ -z "${_lokyr_injecting-}" ] || builtin return 0

