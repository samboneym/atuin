#!/bin/bash
# Usage: run.sh <atuin binary> <output file>
# Runs `atuin threads import --harness claude-code` in a throwaway home whose config captures
# Codex only, with a daemon running and one Claude Code session on disk.
set -euo pipefail
bin=$1 out=$2
home=$(mktemp -d /tmp/atuin-shot-XXXX)
trap 'kill $daemon 2>/dev/null || true; wait $daemon 2>/dev/null || true; rm -rf "$home"' EXIT
mkdir -p "$home/bin" "$home/.config" "$home/.local/share" "$home/.cache" "$home/tmp" "$home/.atuin" "$home/project"
ln -s "$bin" "$home/bin/atuin"
cat > "$home/.atuin/config.toml" <<'EOF'
auto_sync = false
[daemon]
enabled = true
autostart = false
[threads]
enabled = true
harnesses = ["codex"]
EOF
# One Claude Code session in ~/project.
proj=$(printf '%s' "$home/project" | sed 's/[^A-Za-z0-9]/-/g')
mkdir -p "$home/.claude/projects/$proj"
sid=11111111-2222-4333-8444-555555555555
now=$(date -u +%Y-%m-%dT%H:%M:%S.000Z)
cat > "$home/.claude/projects/$proj/$sid.jsonl" <<EOF
{"parentUuid":null,"isSidechain":false,"userType":"external","cwd":"$home/project","sessionId":"$sid","version":"2.1.0","gitBranch":"main","type":"user","message":{"role":"user","content":"list the files here"},"uuid":"aaaaaaaa-0000-4000-8000-000000000001","timestamp":"$now"}
{"parentUuid":"aaaaaaaa-0000-4000-8000-000000000001","isSidechain":false,"userType":"external","cwd":"$home/project","sessionId":"$sid","version":"2.1.0","gitBranch":"main","type":"assistant","message":{"id":"msg_1","type":"message","role":"assistant","model":"claude","content":[{"type":"text","text":"There are no files yet."}],"stop_reason":"end_turn","usage":{"input_tokens":10,"output_tokens":5,"cache_read_input_tokens":0,"cache_creation_input_tokens":0}},"uuid":"aaaaaaaa-0000-4000-8000-000000000002","timestamp":"$now"}
EOF
env_run() {
  env -i HOME="$home" XDG_CONFIG_HOME="$home/.config" XDG_DATA_HOME="$home/.local/share" \
    XDG_CACHE_HOME="$home/.cache" TMPDIR="$home/tmp" PATH="$home/bin:/usr/bin:/bin" \
    TERM=xterm-256color ATUIN_UPDATE_CHECK=false ATUIN_AUTO_SYNC=false \
    ATUIN_DAEMON__SOCKET_PATH="$home/daemon.sock" "$@"
}
env_run atuin store status >/dev/null 2>&1
env_run atuin daemon start >"$home/daemon.log" 2>&1 &
daemon=$!
for _ in $(seq 1 100); do [ -S "$home/daemon.sock" ] && break; sleep 0.1; done
env_run atuin threads list >/dev/null 2>&1 || true
cd "$home/project"
{
  echo '$ atuin threads import --harness claude-code'
  env_run atuin threads import --harness claude-code 2>&1 || true
  echo
  echo '$ atuin threads list'
  env_run atuin threads list 2>&1 || true
} > "$out"
cat "$out"
