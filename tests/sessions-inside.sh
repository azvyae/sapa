#!/bin/bash
# The part of tests/sessions.sh that runs in the container.
set -euo pipefail
fail() {
    echo "FAILED: $*" >&2
    find /run/systemd/sessions -type f -exec head -50 {} + 2>/dev/null | grep -aE '==>|^(UID|CLASS|REMOTE|ACTIVE|STATE|SEAT|TTY)=' || true
    journalctl -u sapa -n 20 --no-pager -o cat || true
    echo '-- everything else'; journalctl -n 60 --no-pager -o cat | grep -av '^sapa' || true
    exit 1
}
systemctl --version | head -1

if command -v dpkg >/dev/null; then admins=sudo ssh=ssh; dpkg -i /src/dist/sapa_*_amd64.deb >/dev/null; elif command -v pacman >/dev/null; then admins=wheel ssh=sshd; pacman -U --noconfirm /src/dist/sapa-*.pkg.tar.zst >/dev/null; else admins=wheel ssh=sshd; dnf install -yq --disablerepo='*' /src/dist/sapa-*.x86_64.rpm; fi
useradd -m -s /bin/bash budi
echo 'budi:right horse' | chpasswd
usermod -aG $admins budi
# Red Hat keeps this file at mode 000 and reads it by capability. On an Ubuntu host, AppArmor's rules
# for unix_chkpwd reach into this container and forbid that, so here the owner may simply read it.
[ "$(stat -c %a /etc/shadow)" != 0 ] || chmod 400 /etc/shadow
systemctl is-active --quiet sapa.socket || fail "socket not running"
budi=$(id -u budi)
install -d -m700 /var/lib/sapa/faces
python3 -c "import json; json.dump({'user': 'budi', 'looks': [{'label': 'x', 'created': 1, 'samples': [json.load(open('/src/crates/sapa/tests/fixtures/face.opencv.json'))]}]}, open('/var/lib/sapa/faces/$budi.json', 'w'))"
SUDO_UID=$budi sapa on

su budi -c 'mkdir -m700 ~/.ssh && ssh-keygen -qt ed25519 -N "" -f ~/.ssh/id_ed25519 && cp ~/.ssh/id_ed25519.pub ~/.ssh/authorized_keys'
mkdir -p /run/sshd && systemctl restart $ssh 2>/dev/null || systemctl start $ssh.service
over_ssh() { su budi -c "ssh -o StrictHostKeyChecking=no -o LogLevel=VERBOSE localhost $(printf %q "$1")" </dev/null 2>&1 || true; }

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
        # Regular files only: older systemd keeps pipes here, and reading one would hang.
        for f in $(find /run/systemd/sessions -type f); do
            grep -qs '^SEAT=seat0' "$f" && grep -qs "^UID=$budi$" "$f" && grep -qs '^ACTIVE=1' "$f" && return
        done
        sleep 0.1
    done
    fail "no active console session"
}
at_console() { echo "$1" > /tmp/run; timeout 20 cat /tmp/said || true; }

# The service writes down every decision. There is no camera here, so a request it accepts
# ends as "not recognised", and one it refuses as "refused to check".
asks='sudo -kS -p "" true'
via_manager="systemd-run --user --pipe --wait -q $asks"
verdict() {
    local since t=$SECONDS
    since=$(journalctl -u sapa -n 0 --show-cursor -q | sed -n 's/^-- cursor: //p') || true
    "$@" </dev/null >/tmp/output 2>&1 || true
    [ $((SECONDS - t)) -le 6 ] || fail "took $((SECONDS - t)) seconds: $*"
    journalctl --sync
    journalctl -u sapa -o cat -q ${since:+--after-cursor="$since"} | grep -aE 'refused to check budi|budi not recognised' | tail -1
}
yes() { local what=$1 v; shift; v=$(verdict "$@") || true; [[ $v == *"not recognised"* ]] || fail "$what should get a face check, got: $v $(cat /tmp/output)"; echo "ok: $what: checked"; }
no() { local what=$1 v; shift; v=$(verdict "$@") || true; [[ $v == *"refused"* ]] || fail "$what must not get a face check, got: $v $(cat /tmp/output)"; echo "ok: $what: refused"; }

no "SSH without anyone at the laptop" over_ssh "$asks"
no "SSH through the user's service manager" over_ssh "XDG_RUNTIME_DIR=/run/user/$budi $via_manager"

console_login
yes "someone at the console" at_console "$asks"
yes "their desktop apps" at_console "$via_manager"

# Nobody pressed a key for any of these, so a person has to be asked, and there is no screen for that.
asked_by() { local what=$1 who=$2 v; shift 2; v=$(verdict "$@") || true; [[ $v == *"no-window, asked by $who" ]] || fail "$what should be asked about for $who, got: $v $(cat /tmp/output)"; echo "ok: $what: a person is asked"; }
# The extra line keeps bash from turning into sudo.
printf '%s\ntrue\n' "$asks" > /tmp/deploy.sh
printf '%s\ntrue\n' "${asks/-kS/-kn}" > /tmp/agent.sh
asked_by "a script" deploy.sh at_console "bash /tmp/deploy.sh"
asked_by "sudo -n, as AI agents use it" agent.sh at_console "bash /tmp/agent.sh"
asked_by "a background job" backup.service at_console "systemd-run --user --unit=backup --pipe --wait -q $asks"
# Only polkit's message to the desktop tells who is behind a dialog.
asked_by "an app prompt" polkit-agent.py at_console "python3 /src/tests/polkit-agent.py pkexec true"
systemctl is-active --quiet sapa-window.socket || fail "nobody can be asked"

no "a system service" systemd-run -q --uid=budi --pipe --wait sudo -kS -p '' true

no "SSH while someone is at the console" over_ssh "$asks"
no "the same through the service manager" over_ssh "XDG_RUNTIME_DIR=/run/user/$budi $via_manager"

# While an SSH login is open, not even the console counts: programs there could be steered from afar.
su budi -c 'ssh -o StrictHostKeyChecking=no localhost sleep 60' </dev/null >/dev/null 2>&1 &
for _ in $(seq 50); do grep -aqs '^REMOTE=1' $(find /run/systemd/sessions -type f) && break; sleep 0.1; done
no "the console during an SSH login" at_console "$asks"
pkill -u budi -x ssh || true
pkill -u budi -x sleep || true
wait || true
for _ in $(seq 100); do grep -aqs '^REMOTE=1' $(find /run/systemd/sessions -type f) || break; sleep 0.1; done
sleep 1
yes "the console after SSH has ended" at_console "$asks"

# A program left behind by an SSH login.
left() { over_ssh "nohup sh -c 'sleep 2; $asks' > /dev/null 2>&1 < /dev/null &"; sleep 3; }
no "a program left running by SSH" left
# The same through the service manager. Its request no longer shows where it came from.
left_job() { over_ssh "nohup sh -c 'sleep 2; XDG_RUNTIME_DIR=/run/user/$budi $via_manager' > /dev/null 2>&1 < /dev/null &"; sleep 3; }
no "a job started by what SSH left running" left_job
for _ in $(seq 100); do grep -aqs '^REMOTE=1' $(find /run/systemd/sessions -type f) || break; sleep 0.1; done
sleep 1
yes "the console once nothing of SSH is left" at_console "$asks"

echo "PASSED: sessions on $(. /etc/os-release; echo "$PRETTY_NAME")"
