#!/bin/bash
# Installs the package in a throwaway container and tests login behaviour there.
#   docker build -t sapa-test --build-arg BASE=ubuntu:24.04 tests
#   docker run --rm -v "$PWD:/src:ro" sapa-test /src/tests/package.sh [auth|origin|settings|timeout|keyring|removal ...]
# The parts do not depend on each other and can run in parallel containers.
set -euo pipefail
export DEBIAN_FRONTEND=noninteractive
deb=$(ls /src/dist/sapa_*_amd64.deb | tail -1)
step() { echo; echo "== $*"; }
fail() { echo "FAILED: $*" >&2; exit 1; }
hexed() { printf %s "$1" | od -An -tx1 | tr -d ' \n'; }

step "install"
dpkg -i "$deb" >/tmp/dpkg.log 2>&1 || { cat /tmp/dpkg.log; exit 1; }
sapa --version
! grep -q pam_sapa /etc/pam.d/common-auth || fail "installing alone must not touch logins"
cp /etc/pam.d/common-auth /tmp/before
cp /etc/pam.d/common-password /tmp/before-password

step "switch on"
useradd -m -s /bin/bash budi
echo 'budi:right horse' | chpasswd
usermod -aG sudo budi
pam-auth-update --enable sapa sapa-password
grep pam_ /etc/pam.d/common-auth | grep -v '^#'
[ "$(grep -n pam_sapa.so /etc/pam.d/common-auth | head -1 | cut -d: -f1)" -lt "$(grep -n pam_unix.so /etc/pam.d/common-auth | cut -d: -f1)" ] || fail "face must come before the password"

# Same layout as Ubuntu's gdm-password.
cat > /etc/pam.d/gdm-password <<'P'
auth    requisite       pam_nologin.so
@include common-auth
auth    optional        pam_gnome_keyring.so
@include common-account
session optional        pam_gnome_keyring.so auto_start
P
fake() { pkill -f fake-service.py || true; rm -f /tmp/requests; if [ "$1" != none ]; then python3 /src/tests/fake-service.py "$@" & sleep 0.5; fi; }
login() { pamtester gdm-password budi authenticate; }
as_budi() { su budi -s /bin/bash -c "$1"; }

part_auth() {
step "service not running: password works"
fake none; rm -f /run/sapa/sapa.sock
echo 'right horse' | login
! echo 'wrong' | login || fail "wrong password accepted"

step "face accepted: no password needed"
fake ok
login </dev/null
as_budi 'sudo -k; sudo -S true </dev/null'
grep -q "^AUTH.sudo.budi" /tmp/requests || fail "sudo did not ask for the face"

step "face refused: password works and is reported once"
fake no
echo 'right horse' | login
! echo 'wrong' | login || fail "wrong password accepted"
[ "$(grep -c '^PASS' /tmp/requests)" = 1 ] || fail "exactly one accepted password expected"
grep -q "^PASS.gdm-password.budi.$(hexed 'right horse')$" /tmp/requests || fail "password not passed on"

step "service sends garbage: password works"
fake garbage
echo 'right horse' | login

step "remote logins never ask for a face"
fake ok
! pamtester -I rhost=192.0.2.7 gdm-password budi authenticate </dev/null || fail "remote face login"
! grep -q '^AUTH' /tmp/requests 2>/dev/null || fail "remote login started the camera"
}

part_origin() {
useradd -m -s /bin/bash ani
echo 'ani:other pony' | chpasswd
budi=$(id -u budi) ani=$(id -u ani)
asked() { grep '^AUTH' /tmp/requests 2>/dev/null || true; }

step "sudo says who called it"
fake ok
as_budi 'sudo -k; sudo -S true </dev/null'
asked | grep -qx "$(printf 'AUTH\tsudo\tbudi\t%s\t0' "$budi")" || fail "wrong caller: $(asked)"

step "su never uses the other person's face"
fake ok
! su ani -s /bin/bash -c 'su budi -c id </dev/null' || fail "ani became budi without a password"
[ -z "$(asked)" ] || fail "su asked for a face: $(asked)"

step "polkit reports the account that asks, not the administrator it names"
fake ok
timeout 30 python3 /src/tests/ask-polkit.py ani budi >/tmp/polkit.log 2>&1 || true
asked
asked | grep -q "^AUTH.polkit-1.budi.$ani." || fail "polkit request not attributed to ani: $(asked) $(cat /tmp/polkit.log)"

step "the real service refuses every one of these"
fake none; rm -f /run/sapa/sapa.sock
mkdir -p /var/lib/sapa/faces
python3 -c "import json; json.dump({'user': 'budi', 'looks': [{'label': 'x', 'created': 1, 'samples': [json.load(open('/src/crates/sapa/tests/fixtures/face.opencv.json'))]}]}, open('/var/lib/sapa/faces/$budi.json', 'w'))"
sapa daemon 2>/tmp/daemon.log & sleep 0.5
say() { python3 -c "
import socket, sys
s = socket.socket(socket.AF_UNIX); s.connect('/run/sapa/sapa.sock'); s.sendall(sys.argv[1].encode().decode('unicode_escape').encode()); print(s.recv(99).decode().strip())" "$1"; }
[ "$(say "AUTH\\tpolkit-1\\tbudi\\t$ani\\t0\\n")" = "NO remote" ] || fail "polkit for another account"
[ "$(say "AUTH\\tsudo\\tbudi\\t$budi\\t0\\n")" = "NO remote" ] || fail "sudo from outside a login session"
[ "$(say "AUTH\\tsudo\\tbudi\\n")" = "NO remote" ] || fail "request without a caller"
[ "$(say "AUTH\\tsu\\tbudi\\t$budi\\t0\\n")" = "NO disabled" ] || fail "su"
cat /tmp/daemon.log
}

part_settings() {
useradd -m -s /bin/bash ani
helper() { (umask 000; echo "$2" | PKEXEC_UID=$(id -u "$1") sapa helper); }

step "a careless umask does not open the settings to everyone"
rm -rf /etc/sapa /var/lib/sapa
helper budi '{"cmd":"config","config":{"admin":false}}' >/dev/null
[ "$(stat -c '%a %U' /etc/sapa)" = "755 root" ] && [ "$(stat -c %a /etc/sapa/config.json)" = 644 ] || fail "$(ls -la /etc/sapa)"

step "an account without administrator rights cannot change shared settings"
for r in '{"cmd":"config","config":{"admin":true}}' '{"cmd":"disable"}' '{"cmd":"enable"}' '{"cmd":"scan"}'; do
    helper ani "$r" | grep -q "An administrator has to do it" || fail "$r"
done
grep -q '"admin": false' /etc/sapa/config.json || fail "setting changed"
grep -q pam_sapa.so /etc/pam.d/common-auth || fail "switched off"

step "an upgrade from 0.1 repairs directories and keeps switches and the stored password"
uid=$(id -u budi)
echo '{"strictness":"strict","login":true,"sudo":false,"apps":true}' > /etc/sapa/config.json
mkdir -p /var/lib/sapa/vault
printf 'right horse' | systemd-creds encrypt --with-key=host --name="sapa-$uid" - "/var/lib/sapa/vault/$uid.cred" 2>/dev/null
chmod 777 /etc/sapa /var/lib/sapa
dpkg -i "$deb" >/tmp/dpkg.log 2>&1 || { cat /tmp/dpkg.log; exit 1; }
[ "$(stat -c %a /etc/sapa) $(stat -c %a /var/lib/sapa)" = "755 700" ] || fail "modes not repaired"
grep -q '"admin": false' /etc/sapa/config.json && grep -q '"strict"' /etc/sapa/config.json || fail "$(cat /etc/sapa/config.json)"
[ "$(ls /var/lib/sapa/vault)" = "$uid-budi.cred" ] || fail "$(ls /var/lib/sapa/vault; cat /tmp/dpkg.log)"
name=$(printf budi | od -An -tx1 | tr -d ' \n')
[ "$(systemd-creds decrypt --name="sapa-$uid-$name" "/var/lib/sapa/vault/$uid-budi.cred" - 2>/dev/null)" = "right horse" ] || fail "password lost"
}

part_timeout() {
step "service hangs: password works after the timeout"
fake hang
t=$SECONDS
echo 'right horse' | login
[ $((SECONDS - t)) -le 12 ] || fail "waited too long"
}

# Logs in through PAM in a fresh session and prints whether the login keyring is locked.
session() {
    local run bus env
    run=/run/user/$(id -u budi)
    rm -rf "$run"; mkdir -p "$run"; chown budi: "$run"; chmod 700 "$run"
    bus=$(as_budi "XDG_RUNTIME_DIR=$run dbus-daemon --session --fork --print-address=1" | head -1)
    env="XDG_RUNTIME_DIR=$run DBUS_SESSION_BUS_ADDRESS=$bus"
    pamtester -E XDG_RUNTIME_DIR="$run" -E DBUS_SESSION_BUS_ADDRESS="$bus" gdm-password budi authenticate open_session
    as_budi "export $env; gnome-keyring-daemon --start --components=secrets >/dev/null 2>&1; sleep 0.5
        gdbus call --session --dest org.freedesktop.secrets --object-path /org/freedesktop/secrets/collection/login \
        --method org.freedesktop.DBus.Properties.Get org.freedesktop.Secret.Collection Locked"
    pkill -u budi gnome-keyring || true
    pkill -u budi dbus-daemon || true
    sleep 0.5
}

part_keyring() {
step "face login opens the keyring"
fake no
echo 'right horse' | session | tee /tmp/out
grep -q false /tmp/out || fail "a password login did not create an open keyring"
[ -s /home/budi/.local/share/keyrings/login.keyring ] || fail "no keyring on disk"
fake ok -
session </dev/null | tee /tmp/out
grep -q true /tmp/out || fail "without the stored password the keyring has to stay locked"
fake ok "$(hexed 'right horse')"
session </dev/null | tee /tmp/out
grep -q false /tmp/out || fail "keyring still locked after a face login"

step "a keyring socket planted before the login gets no password"
cat > /etc/pam.d/gdm-check <<'P'
auth requisite pam_sapa.so
auth optional  pam_exec.so expose_authtok quiet /usr/bin/tee /tmp/authtok
P
run=/run/user/$(id -u budi)
rm -rf "$run"; mkdir -p "$run/keyring"
rm -f /tmp/authtok; pamtester gdm-check budi authenticate </dev/null
grep -q 'right horse' /tmp/authtok || fail "the check itself does not see the password"
touch "$run/keyring/control"
rm -f /tmp/authtok; pamtester gdm-check budi authenticate </dev/null
! grep -q 'right horse' /tmp/authtok || fail "password handed out beside a planted socket"

step "password change is passed on"
fake no
printf 'new longer horse 42\nnew longer horse 42\n' | pamtester passwd budi chauthtok || echo 'budi:new longer horse 42' | chpasswd
grep -q "PASS.*$(hexed 'new longer horse 42')" /tmp/requests || fail "new password not passed on"
}

part_removal() {
step "removal restores the login files"
mkdir -p /etc/sapa /var/lib/sapa/faces
fake none
dpkg -P sapa >/tmp/dpkg.log 2>&1 || { cat /tmp/dpkg.log; exit 1; }
cmp /tmp/before /etc/pam.d/common-auth
cmp /tmp/before-password /etc/pam.d/common-password
echo 'right horse' | pamtester gdm-password budi authenticate
[ ! -e /etc/sapa ] && [ ! -e /var/lib/sapa ] || fail "files left behind"
}

for part in "${@:-auth origin settings timeout keyring removal}"; do for p in $part; do "part_$p"; done; done
echo; echo "PASSED: ${*:-everything} on $(. /etc/os-release; echo "$PRETTY_NAME")"
