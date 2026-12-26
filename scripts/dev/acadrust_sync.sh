#!/bin/bash
# The DWG/DXF codec's repository kept up to date (docs/adr/dosya-bicimleri.md, 9512). Owner's request, 26 December 2026.
#
#   scripts/dev/acadrust_sync.sh          # the hook: at most once an hour, silent when there is nothing to say
#   scripts/dev/acadrust_sync.sh --now    # at once, and says how things stand
#
# Moves the main of the owner's repository forward to the main of the project it was forked from. Forward only: commits
# of the owner's own are never overwritten, they are said instead. Says how far Cargo.lock is behind; the lock itself
# moves only in a commit that measures and tests the codec, never here. No network or no right to push is no error.
set -u
FORK=mcihad/acadrust
SOURCE=hakanaktt/acadrust
now=${1:-}
[ "$now" = --now ] || cat > /dev/null   # the hook's input is not needed
cd "$(dirname "${BASH_SOURCE[0]}")/../.." || exit 0
command -v gh > /dev/null || exit 0
stamp="$(git rev-parse --git-common-dir)/acadrust-sync"
if [ "$now" != --now ] && [ -n "$(find "$stamp" -mmin -60 2> /dev/null)" ]; then exit 0; fi
touch "$stamp"

api() { timeout 10 gh api "$@" 2> /dev/null; }
[ "$(api "repos/$FORK" --jq .permissions.push)" = true ] || { [ -z "$now" ] || echo "acadrust: $FORK okunamadı ya da yazma yetkisi yok."; exit 0; }
read -r ahead own <<< "$(api "repos/$FORK/compare/main...${SOURCE%%/*}:main" --jq '"\(.ahead_by) \(.behind_by)"')"
case "${ahead:-}${own:-}" in '' | *[!0-9]*) [ -z "$now" ] || echo "acadrust: karşılaştırma okunamadı."; exit 0 ;; esac
if [ "$own" -gt 0 ]; then
  echo "acadrust: $FORK'ta $own özel commit var, $SOURCE $ahead commit ileride; kendiliğinden birleştirilmedi."
elif [ "$ahead" -gt 0 ]; then
  if timeout 30 gh repo sync "$FORK" --branch main > /dev/null 2>&1; then
    echo "acadrust: $FORK, $SOURCE'tan $ahead commit ileri alındı."
  else
    echo "acadrust: $FORK ileri alınamadı ($ahead commit geride): scripts/dev/acadrust_sync.sh --now"
  fi
elif [ -n "$now" ]; then
  echo "acadrust: $FORK güncel."
fi
locked=$(grep -A2 '^name = "acadrust"$' Cargo.lock | sed -n 's/.*#\([0-9a-f]\{40\}\)".*/\1/p')
behind=$(api "repos/$FORK/compare/$locked...main" --jq .ahead_by)
case "${behind:-0}" in 0 | *[!0-9]*) [ -z "$now" ] || echo "acadrust: Cargo.lock güncel." ;;
  *) echo "acadrust: Cargo.lock $behind commit geride (${locked:0:9}); cargo update -p acadrust, ölçüm ve testlerle ayrı bir commit'te." ;; esac
exit 0
