#!/bin/sh
# Stands in for an agent program, so that you can try the loop without one. It writes a page from the task.
set -eu
name=$(sed -n 's/^# //p' TASK.md | tr 'A-Z ' 'a-z-')
{
    sed -n 1p TASK.md
    echo
    echo "Made from:"
    if [ -d inputs ]; then (cd inputs && find . -type f | sort); fi
} > "outputs/$name.md"
factkeep push --done --note "Written by a stand-in."
