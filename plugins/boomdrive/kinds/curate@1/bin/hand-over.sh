#!/bin/sh
# Hands the file that the agent wrote to millpond, for the drive that the
# launch's parameters name. The one argument is the place's file of the
# launch's parameters, which holds the drive's id and nothing else; the
# agent's report, sorted.json, is in the same folder. Flume gives the
# place's id in FLUME_PLACE_ID. millpond alone checks the file.
#
# It exits 4 once millpond has taken the file; 3 where the file goes back to
# the agent, with why in this output; and 5 where the sort ends as failed,
# at the second refusal or with no millpond on the computer. A refused file
# is set aside as refused.json, so that the agent writes a new one and can
# read the old one, and the next run knows that one was refused before.
set -u

drive=$(cat "$1")
own=$(dirname "$1")
sorted="$own/sorted.json"
refused="$own/refused.json"

if ! command -v millpond >/dev/null; then
  echo "This computer has no millpond on its PATH." >&2
  exit 5
fi

if millpond curate "$sorted" --drive "$drive" --run "$FLUME_PLACE_ID"; then exit 4; fi

# The first refusal goes back to the agent, and the second ends the sort.
echo "millpond refused the file, for the reason above." >&2
if [ -e "$refused" ]; then exit 5; fi
mv "$sorted" "$refused"
exit 3
