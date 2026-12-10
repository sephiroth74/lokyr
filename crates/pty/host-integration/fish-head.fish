# lokyr-shell-integration: Lokyr's install wrote this file, and its removal takes it away.
# Lokyr's shell integration for fish on a host, which Lokyr's install put
# in the user's conf.d, which fish reads by itself: in a fish before 4,
# which tells them itself from 4 on, the marks of OSC 133 around each
# prompt, its input, a command's output and its exit status, and the folder
# of OSC 7, of the host's name. In an interactive fish of a terminal alone,
# of none that `dumb` or `linux` names, which tell no marks. Its functions
# are Lokyr's own integration's, which, where both load, as on a Mac that
# is its own host, are defined once.

set -q TERM[1]; and not contains -- "$TERM" "" dumb linux; or exit 0

