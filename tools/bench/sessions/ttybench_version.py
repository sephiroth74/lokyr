"""Whether the ttybench that a session runs is recent enough for the
sessions of this folder: 0.5.1 or later, which waits before each run for a
quiet Mac, runs again a run that another process's work disturbed, as each
session's `[quiet]` table tells, and tolerates during the runs that record
a trace the machine's agents that `TTYBENCH_TOLERATE_DURING_TRACES` names.

    python3 ttybench_version.py [ttybench]

exits of 0 when it is, else of 1 after telling what to install.
"""

import subprocess
import sys

LEAST = (0, 5, 1)


def version_of(text):
    """The version of `ttybench --version`'s `text`, as `ttybench 0.5.0`,
    or None."""
    words = text.split()
    if len(words) < 2 or words[0] != "ttybench":
        return None
    parts = words[1].split("-", 1)[0].split(".")
    try:
        return tuple(int(part) for part in parts)
    except ValueError:
        return None


def check(ttybench):
    """None when `ttybench` is recent enough, else what to tell."""
    least = ".".join(str(part) for part in LEAST)
    try:
        output = subprocess.run(
            [ttybench, "--version"], capture_output=True, text=True, check=False
        ).stdout
    except OSError as error:
        return f"no {ttybench}: {error.strerror}; cargo install ttybench --locked, of {least} or later"
    version = version_of(output)
    if version is None:
        return f"{ttybench} tells no version: cargo install ttybench --locked, of {least} or later"
    if version < LEAST:
        found = ".".join(str(part) for part in version)
        return (
            f"{ttybench} is {found}: these sessions take {least} or later, "
            "which waits for a quiet Mac before each run; cargo install ttybench --locked"
        )
    return None


def main(argv):
    told = check(argv[1] if len(argv) > 1 else "ttybench")
    if told is None:
        return 0
    print(told, file=sys.stderr)
    return 1


if __name__ == "__main__":
    sys.exit(main(sys.argv))
