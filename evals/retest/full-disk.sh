#!/bin/sh
# The full disk, on a disk image of 60 MB that is made and taken away here. macOS only.
#   full-disk.sh PATH_TO_FACTKEEP
set -eu
here=$(cd "$(dirname "$0")" && pwd)
place=$(mktemp -d)
trap 'hdiutil detach "$place/disk" -quiet || hdiutil detach "$place/disk" -force -quiet || true; rm -f "$place/small.dmg"; rmdir "$place/disk" "$place" 2>/dev/null || true' EXIT
mkdir "$place/disk"
hdiutil create -size 60m -fs APFS -volname retest -quiet "$place/small.dmg"
hdiutil attach "$place/small.dmg" -mountpoint "$place/disk" -nobrowse -quiet
python3 "$here/crashes.py" "$1" full "$place/disk"
