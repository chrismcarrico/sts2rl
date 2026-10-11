#!/bin/sh
# Creates an isolated worktree for a porting package: tools/new_worktree.sh <pkg>
# Lives under game/target/port/ (on disk, gitignored); gets its own cargo target dir.
set -e
pkg="$1"
repo="$(git -C "$(dirname "$0")" rev-parse --show-toplevel)"
main="$(git -C "$repo" worktree list --porcelain | head -1 | cut -d' ' -f2)"
wt="$main/game/target/port/wt-$pkg"
mkdir -p "$main/game/target/port"
git -C "$main" worktree add -q "$wt" -b "port/$pkg"
ln -s "$main/.reference" "$wt/.reference"
echo "$wt"
