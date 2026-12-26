#!/usr/bin/env bash
# Background services and the heavy-work lock for the root Makefile.
#
# A service runs in its own session and process group (setsid), with its PID
# in .run/<name>.pid and its output in .run/<name>.log. `stop` ends the whole
# group (cargo and the program it started): INT as Ctrl+C would, TERM
# after 3 s, KILL after 10 s, so nothing is left behind.
#
# `heavy` runs a build, test or measurement under the shared lock
# /tmp/kentos-heavy.lock, one at a time on this machine (CLAUDE.md §2): a
# second one waits instead of starving the desktop. On Linux it runs in a
# systemd scope of its own: at most 8 cores and 10 GB, and the owner's other
# work goes first. Over the limit the job is stopped, not the desktop.
# KENTOS_HEAVY_UNLIMITED=1 lifts the limits (a performance measurement).
#
#   scripts/dev/svc.sh start <name> <command…>   start in the background
#   scripts/dev/svc.sh stop <name…>              stop (no name: every service)
#   scripts/dev/svc.sh running <name>            exit 0 when it runs
#   scripts/dev/svc.sh wait <name> <url> [s]     wait until the URL answers
#   scripts/dev/svc.sh status                    what runs, since when
#   scripts/dev/svc.sh heavy <command…>          run under the lock
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
RUN="$ROOT/.run"
LOCK="${KENTOS_HEAVY_LOCK:-/tmp/kentos-heavy.lock}"
mkdir -p "$RUN"

pid_of() { cat "$RUN/$1.pid" 2>/dev/null; }

# The group outlives its leader (a child may still be closing), so ask for the group.
running() {
  local pid
  pid=$(pid_of "$1") || return 1
  [ -n "$pid" ] && pgrep -g "$pid" >/dev/null 2>&1
}

start() {
  local name=$1
  shift
  if running "$name"; then
    echo "• $name zaten çalışıyor (PID $(pid_of "$name")); yeniden başlatmak için: make stop-$name"
    return 0
  fi
  {
    echo "── $(date '+%F %T') başlatıldı: $*"
  } >"$RUN/$name.log"
  # Not a group leader here (no job control in a script), so setsid does not
  # fork: the PID below is the new group's id and `exec` keeps it. macOS has
  # no setsid: Python's os.setsid makes the same session and group, then execs.
  if command -v setsid >/dev/null 2>&1; then
    setsid bash -c 'exec "$@"' _ "$@" >>"$RUN/$name.log" 2>&1 </dev/null &
  else
    python3 -c 'import os, sys; os.setsid(); os.execvp(sys.argv[1], sys.argv[1:])' \
      bash -c 'exec "$@"' _ "$@" >>"$RUN/$name.log" 2>&1 </dev/null &
  fi
  echo $! >"$RUN/$name.pid"
  echo "• $name başladı (PID $!, günlük .run/$name.log)"
}

stop_one() {
  local name=$1 pid
  pid=$(pid_of "$name") || { echo "• $name çalışmıyor"; return 0; }
  if ! pgrep -g "$pid" >/dev/null 2>&1; then
    rm -f "$RUN/$name.pid"
    echo "• $name çalışmıyordu"
    return 0
  fi
  # INT first, as Ctrl+C would. TERM after 3 s, KILL after 10 s.
  kill -INT -- "-$pid" 2>/dev/null || true
  for i in $(seq 1 50); do
    pgrep -g "$pid" >/dev/null 2>&1 || break
    [ "$i" -eq 15 ] && kill -TERM -- "-$pid" 2>/dev/null
    sleep 0.2
  done
  if pgrep -g "$pid" >/dev/null 2>&1; then
    kill -KILL -- "-$pid" 2>/dev/null || true
    echo "• $name 10 sn içinde kapanmadı, zorla durduruldu"
  else
    echo "• $name durduruldu"
  fi
  rm -f "$RUN/$name.pid"
}

stop() {
  local names=("$@") f
  if [ ${#names[@]} -eq 0 ]; then
    for f in "$RUN"/*.pid; do
      [ -e "$f" ] && names+=("$(basename "$f" .pid)")
    done
  fi
  [ ${#names[@]} -eq 0 ] && { echo "• çalışan servis yok"; return 0; }
  for n in "${names[@]}"; do stop_one "$n"; done
}

wait_url() {
  local name=$1 url=$2 seconds=${3:-60} i
  for i in $(seq 1 $((seconds * 5))); do
    if curl -fsS -o /dev/null --max-time 2 "$url" 2>/dev/null; then
      echo "• $name hazır: $url"
      return 0
    fi
    if ! running "$name"; then
      echo "• $name başlarken kapandı; günlüğün sonu (.run/$name.log):" >&2
      tail -n 25 "$RUN/$name.log" >&2
      return 1
    fi
    [ "$i" -eq 25 ] && echo "  $name bekleniyor… (ilk derleme sürebilir; günlük .run/$name.log)"
    sleep 0.2
  done
  echo "• $name $seconds sn içinde yanıt vermedi; günlük .run/$name.log" >&2
  return 1
}

status() {
  local f name pid any=0
  for f in "$RUN"/*.pid; do
    [ -e "$f" ] || continue
    any=1
    name=$(basename "$f" .pid)
    pid=$(cat "$f")
    if pgrep -g "$pid" >/dev/null 2>&1; then
      echo "  ● $name  çalışıyor  PID $pid, $(ps -o etime= -p "$pid" 2>/dev/null | tr -d ' ' || echo '?') süredir"
    else
      echo "  ○ $name  durmuş (eski PID $pid; make stop temizler)"
    fi
  done
  [ "$any" -eq 1 ] || echo "  (çalışan servis yok)"
}

# The lock is BSD-style on the descriptor this shell keeps open: flock on Linux, lockf on macOS (it has no flock;
# without this the lock was silently skipped there). The command does not inherit the descriptor, so a process it
# leaves behind cannot hold the lock after it ends.
heavy() {
  exec 9>"$LOCK"
  if command -v flock >/dev/null 2>&1; then
    if ! flock -n 9; then
      echo "• başka bir ağır iş sürüyor (kilit $LOCK); bitmesi bekleniyor…"
      flock -w 1800 9 || { echo "• kilit 30 dk içinde boşalmadı; vazgeçildi" >&2; exit 1; }
    fi
  elif command -v lockf >/dev/null 2>&1; then
    if ! lockf -s -t 0 9; then
      echo "• başka bir ağır iş sürüyor (kilit $LOCK); bitmesi bekleniyor…"
      lockf -s -t 1800 9 || { echo "• kilit 30 dk içinde boşalmadı; vazgeçildi" >&2; exit 1; }
    fi
  else
    echo "• ne flock ne lockf var: ağır iş kilitsiz koşuyor; aynı anda ikincisini başlatmayın" >&2
    exec "$@"
  fi
  export RUST_TEST_THREADS="${RUST_TEST_THREADS:-8}"
  local limits=()
  if [ -z "${KENTOS_HEAVY_UNLIMITED:-}" ] && command -v systemd-run >/dev/null 2>&1; then
    limits=(systemd-run --user --scope --quiet --collect --expand-environment=no
      -p CPUQuota=800% -p CPUWeight=20 -p MemoryMax=10G -p MemorySwapMax=1G --)
    # No user manager (a container, a bare ssh session): the job runs with the lower priority only.
    "${limits[@]}" true 2>/dev/null || limits=()
  fi
  ${limits[@]+"${limits[@]}"} nice -n 10 "$@" 9>&- || {
    local code=$?
    [ "$code" -ne 137 ] || echo "• iş durduruldu (KILL); 10 GB bellek sınırını aşmış olabilir: işi bölün" >&2
    exit "$code"
  }
}

cmd=${1:-}
shift || true
case "$cmd" in
  start) start "$@" ;;
  stop) stop "$@" ;;
  running) running "$1" ;;
  wait) wait_url "$@" ;;
  status) status ;;
  heavy) heavy "$@" ;;
  *)
    sed -n '2,21p' "$0" | sed 's/^# \{0,1\}//'
    exit 2
    ;;
esac
