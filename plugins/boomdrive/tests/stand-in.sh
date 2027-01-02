#!/bin/sh
# Stands in for millpond in the tests of hand-over.sh: it writes each word that
# it was given on a line of the file STAND_IN_ASKED, and exits as STAND_IN_EXIT
# says.
printf '%s\n' "$@" >>"$STAND_IN_ASKED"
echo "the stand-in exits $STAND_IN_EXIT" >&2
exit "$STAND_IN_EXIT"
