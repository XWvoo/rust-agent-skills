#!/usr/bin/env sh
# Install the Rust agent skills.
#
#   ./install.sh                 # Claude Code, for you (~/.claude/skills)
#   ./install.sh --project       # Claude Code, this project only (./.claude/skills)
#   ./install.sh --dir PATH      # any agent that reads SKILL.md folders
#
# One-liner:
#   curl -fsSL https://raw.githubusercontent.com/XWvoo/rust-agent-skills/main/install.sh | sh
set -eu

REPO="https://github.com/XWvoo/rust-agent-skills"
TARGET="${HOME}/.claude/skills"

while [ $# -gt 0 ]; do
  case "$1" in
    --project) TARGET="./.claude/skills" ;;
    --dir) shift; TARGET="${1:?--dir needs a path}" ;;
    -h|--help) sed -n '2,9p' "$0"; exit 0 ;;
    *) echo "unknown option: $1" >&2; exit 2 ;;
  esac
  shift
done

# Use the local checkout if we're inside one, otherwise clone to a temp dir.
SRC="$(cd "$(dirname "$0")" 2>/dev/null && pwd)/skills"
if [ ! -d "$SRC" ]; then
  TMP="$(mktemp -d)"
  trap 'rm -rf "$TMP"' EXIT
  git clone --depth 1 --quiet "$REPO" "$TMP/repo"
  SRC="$TMP/repo/skills"
fi

mkdir -p "$TARGET"
count=0
for skill in "$SRC"/*/; do
  name="$(basename "$skill")"
  rm -rf "${TARGET:?}/$name"
  cp -R "$skill" "$TARGET/$name"
  count=$((count + 1))
  echo "  installed $name"
done

echo "Installed $count Rust skills into $TARGET"
