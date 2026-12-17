#!/usr/bin/env bash
# Push this repo to its remote.
#
# Written after a typo in the token path cost twenty minutes of a silent hang: `git push` with an
# empty Authorization header waits for credentials on a terminal that does not exist, so the script
# just sits there. One script, one path, and a timeout so a hang is a hang and not a mystery.
#
# Usage: tools/push.sh [remote] [branch]
set -u
cd "$(dirname "$0")/.." || exit 1

REMOTE=${1:-origin}
BRANCH=${2:-work}
TOKEN_FILE=/mnt/c/Users/xqli/cvpaul.git.tok

if [ ! -r "$TOKEN_FILE" ]; then
    echo "tools/push.sh: cannot read $TOKEN_FILE" >&2
    exit 1
fi
TOK=$(tr -d '\r\n' < "$TOKEN_FILE")
if [ -z "$TOK" ]; then
    echo "tools/push.sh: $TOKEN_FILE is empty" >&2
    exit 1
fi
B64=$(printf 'CVPaul:%s' "$TOK" | base64 -w0)
HDR="http.https://github.com/.extraheader=Authorization: Basic $B64"

timeout --kill-after=10s 240s git -c "$HDR" push --porcelain "$REMOTE" "$BRANCH" 2>&1 | tail -3
rc=${PIPESTATUS[0]}
if [ "$rc" -ne 0 ]; then
    echo "tools/push.sh: push of $BRANCH failed" >&2
    exit "$rc"
fi
# The studio branch and master are kept identical; pushing one without the other is how they drift.
timeout --kill-after=10s 240s git -c "$HDR" push --porcelain "$REMOTE" "$BRANCH:master" 2>&1 | tail -2
rc=${PIPESTATUS[0]}
if [ "$rc" -ne 0 ]; then
    echo "tools/push.sh: push of $BRANCH:master failed" >&2
    exit "$rc"
fi
echo "tools/push.sh: $(git log --oneline -1)"
