# Lokyr's shell integration for zsh on a host, which Lokyr's install put
# there and a line of the user's .zshrc loads: the marks of OSC 133 around
# each prompt, its input, a command's output and its exit status, and the
# folder of OSC 7, of the host's name. In an interactive shell of a
# terminal alone, of none that `dumb` or `linux` names, which tell no
# marks; once a shell, whatever loads it again, and none where Lokyr's own
# integration loaded first, as on a Mac that is its own host.

[[ -o interactive && -n ${TERM-} && $TERM != dumb && $TERM != linux ]] || builtin return 0

