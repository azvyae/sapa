#!/bin/bash
# The part of tests/sessions.sh that runs in the container.
set -euo pipefail
fail() {
    echo "FAILED: $*" >&2
    head -50 /run/systemd/sessions/* 2>/dev/null | grep -aE '==>|^(UID|CLASS|REMOTE|ACTIVE|STATE|SEAT|TTY)=' || true
    journalctl -u sapa -n 20 --no-pager -o cat || true
    exit 1
}
systemctl --version | head -1

dpkg -i /src/dist/sapa_*_amd64.deb >/dev/null
useradd -m -s /bin/bash budi
echo 'budi:right horse' | chpasswd
usermod -aG sudo budi
pam-auth-update --enable sapa sapa-password
systemctl is-active --quiet sapa.socket || fail "socket not running"
budi=$(id -u budi)
install -d -m700 /var/lib/sapa/faces
python3 -c "import json; json.dump({'user': 'budi', 'looks': [{'label': 'x', 'created': 1, 'samples': [json.load(open('/src/crates/sapa/tests/fixtures/face.opencv.json'))]}]}, open('/var/lib/sapa/faces/$budi.json', 'w'))"

su budi -c 'mkdir -m700 ~/.ssh && ssh-keygen -qt ed25519 -N "" -f ~/.ssh/id_ed25519 && cp ~/.ssh/id_ed25519.pub ~/.ssh/authorized_keys'
mkdir -p /run/sshd && systemctl restart ssh 2>/dev/null || systemctl start ssh.service
over_ssh() { su budi -c "ssh -o StrictHostKeyChecking=no -o LogLevel=ERROR localhost $(printf %q "$1")" </dev/null 2>&1 || true; }

# A console login whose shell runs what is written to a pipe.
mkfifo -m666 /tmp/run /tmp/said
cat > /tmp/shell.sh <<'S'
while true; do
    read -r line < /tmp/run
    bash -c "$line" < /dev/null > /tmp/said 2>&1
done
S
console_login() {
    systemd-run -q --unit=console -p PAMName=login -p User=budi -p TTYPath=/dev/tty9 -p StandardInput=tty -p StandardOutput=journal bash /tmp/shell.sh
    chvt 9 || true
    for _ in $(seq 50); do
        grep -lqs '^SEAT=seat0' /run/systemd/sessions/* && grep -hs -A30 "^UID=$budi" $(grep -ls '^SEAT=seat0' /run/systemd/sessions/*) | grep -q '^ACTIVE=1' && return
        sleep 0.1
    done
    fail "no active console session"
}
at_console() { echo "$1" > /tmp/run; timeout 20 cat /tmp/said || true; }

# There is no camera here, so an accepted request says "Look at the camera" and then gives up.
asks='sudo -kS -p "" true'
via_manager="systemd-run --user --pipe --wait -q $asks"
yes() { [[ $2 == *"Look at the camera"* ]] || fail "$1 should get a face check, got: $2"; echo "ok: $1 gets a face check"; }
no() { [[ $2 != *"Look at the camera"* && $2 == *"Your face counts only"* ]] || fail "$1 must not get a face check, got: $2"; echo "ok: $1 gets none"; }
quick() { local t=$SECONDS; "$@"; [ $((SECONDS - t)) -le 5 ] || fail "took $((SECONDS - t)) seconds: $*"; }

no "SSH without anyone at the laptop" "$(quick over_ssh "$asks")"
no "SSH through the user's service manager" "$(quick over_ssh "XDG_RUNTIME_DIR=/run/user/$budi $via_manager")"

console_login
yes "someone at the console" "$(quick at_console "$asks")"
yes "their desktop apps" "$(quick at_console "$via_manager")"
no "a system service" "$(systemd-run -q --uid=budi --pipe --wait sudo -kS -p '' true </dev/null 2>&1 || true)"

no "SSH while someone is at the console" "$(over_ssh "$asks")"
no "the same through the service manager" "$(over_ssh "XDG_RUNTIME_DIR=/run/user/$budi $via_manager")"

# While an SSH login is open, not even the console counts: programs there could be steered from afar.
su budi -c 'ssh -o StrictHostKeyChecking=no localhost sleep 60' </dev/null >/dev/null 2>&1 &
for _ in $(seq 50); do grep -qs '^REMOTE=1' /run/systemd/sessions/* && break; sleep 0.1; done
no "the console during an SSH login" "$(at_console "$asks")"
pkill -u budi -x ssh; wait || true
sleep 1
yes "the console after SSH has ended" "$(at_console "$asks")"

# A program left behind by an SSH login.
over_ssh "nohup sh -c 'sleep 2; $asks' > /tmp/left 2>&1 < /dev/null &" >/dev/null
sleep 4
no "a program left running by SSH" "$(cat /tmp/left)"

echo "PASSED: sessions on $(. /etc/os-release; echo "$PRETTY_NAME")"
