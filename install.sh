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
MARKER="rust-error-handling" # a skill that only this repo ships
TARGET="${HOME}/.claude/skills"

usage() {
  cat <<'EOF'
Install the Rust agent skills.

  install.sh                 Claude Code, for you (~/.claude/skills)
  install.sh --project       Claude Code, this project only (./.claude/skills)
  install.sh --dir PATH      any agent that reads SKILL.md folders
EOF
}

while [ $# -gt 0 ]; do
  case "$1" in
    --project) TARGET="./.claude/skills" ;;
    --dir) shift; TARGET="${1:?--dir needs a path}" ;;
    -h|--help) usage; exit 0 ;;
    *) echo "unknown option: $1" >&2; usage >&2; exit 2 ;;
  esac
  shift
done

# Use the checkout this script lives in. When piped from curl, $0 is the
# shell, not this file, so never guess from the current directory: clone.
SRC=""
case "$0" in
  *install.sh)
    here="$(cd "$(dirname "$0")" && pwd)"
    [ -f "$here/skills/$MARKER/SKILL.md" ] && SRC="$here/skills"
    ;;
esac
if [ -z "$SRC" ]; then
  command -v git >/dev/null 2>&1 || { echo "error: git is required" >&2; exit 1; }
  TMP="$(mktemp -d)"
  trap 'rm -rf "$TMP"' EXIT
  git clone --depth 1 --quiet "$REPO" "$TMP/repo"
  SRC="$TMP/repo/skills"
fi

mkdir -p "$TARGET"
count=0
for skill in "$SRC"/*/; do
  [ -f "$skill/SKILL.md" ] || continue
  name="$(basename "$skill")"
  rm -rf "${TARGET:?}/$name"
  cp -R "$skill" "$TARGET/$name"
  count=$((count + 1))
  echo "  installed $name"
done

[ "$count" -eq 1 ] && s="" || s="s"
echo "Installed $count skill$s into $TARGET"
