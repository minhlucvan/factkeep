#!/bin/sh
# Starts one agent program for each task, in the folder of the task:
#
#   ./loop.sh PROGRAM [ARGUMENT...]
#
# The program reads TASK.md there and ends its task itself, with `factkeep push --done`, `ask` or `give-up`.
#
# MINUTES  how long one task may take, 1 to 240. Without it, 120
# WORK     where the folders are made. Without it, ./work
# ONCE=1   ends when no task is ready, and does not wait for more
set -u

if [ $# -eq 0 ]; then
    echo "usage: ./loop.sh PROGRAM [ARGUMENT...]" >&2
    exit 2
fi
work=${WORK:-work}
mkdir -p "$work" || exit 2
work=$(cd "$work" && pwd)
# Each loop is a running copy of its own, so two never hold the same task.
FACTKEEP_INSTANCE="loop-$(date +%s)-$$"
export FACTKEEP_INSTANCE
folder=
number=0

# Gives the task back if it is still held. If the program has ended it, this is refused, and that is fine.
give_back() {
    [ -f "$folder/.factkeep.task.json" ] && (cd "$folder" && factkeep give-up "$1") > /dev/null 2>&1
}

trap 'give_back "The loop was stopped."; exit 130' INT TERM

while :; do
    number=$((number + 1))
    folder="$work/$FACTKEEP_INSTANCE-$number"
    if ! factkeep pull --into "$folder" --minutes "${MINUTES:-120}"; then
        give_back "The folder of the task could not be made."
        [ -n "${ONCE:-}" ] && exit 2
        sleep 10
    elif [ -f "$folder/TASK.md" ]; then
        (cd "$folder" && "$@") < /dev/null
        code=$?
        give_back "The agent program ended with $code and did not finish the task. Its files are in $folder"
    elif [ -n "${ONCE:-}" ]; then
        exit 0
    else
        factkeep inbox --wait > /dev/null || sleep 10
    fi
done
