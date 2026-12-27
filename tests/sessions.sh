#!/bin/bash
# Checks who gets a face check with real logins on a real systemd: at a console, over SSH, both.
# Usage: tests/sessions.sh IMAGE   (built from tests/Dockerfile, stage "sessions")
#
# Meant for CI machines. The container is privileged and switches the machine's text console,
# so do not run it on a computer you are using.
set -euo pipefail
[ -n "${CI:-}" ] || { echo "This switches the screen of the machine it runs on. Set CI=1 if that is fine." >&2; exit 1; }
cd "$(dirname "$0")/.."
box=$(docker run -d --privileged --cgroupns=private --tmpfs /run --tmpfs /tmp -v "$PWD:/src:ro" "$1")
trap 'docker rm -f "$box" >/dev/null' EXIT
# It answers "running" or "degraded" once started; before that there may be nothing to ask.
for _ in $(seq 60); do
    state=$(docker exec "$box" systemctl is-system-running --wait 2>/dev/null) || true
    [[ $state == running || $state == degraded ]] && break
    sleep 0.5
done
echo "system: $state"
docker exec -e LANG=C.UTF-8 "$box" bash /src/tests/sessions-inside.sh
