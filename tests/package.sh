#!/bin/bash
# Installs the package in a throwaway container and tests login behaviour there.
#   docker build --target base -t sapa-test --build-arg BASE=ubuntu:24.04 tests
#   docker run --rm -v "$PWD:/src:ro" sapa-test /src/tests/package.sh [auth|origin|settings|profile|timeout|keyring|removal ...]
# The parts do not depend on each other and can run in parallel containers.
set -euo pipefail
export DEBIAN_FRONTEND=noninteractive
budis_faces='import json, os; os.makedirs("/var/lib/sapa/faces", mode=0o700, exist_ok=True); json.dump({"user": "budi", "looks": [{"label": "x", "created": 1, "samples": [json.load(open("/src/crates/sapa/tests/fixtures/face.opencv.json"))]}]}, open("/var/lib/sapa/faces/%d.json" % __import__("pwd").getpwnam("budi").pw_uid, "w"))'
if command -v dpkg >/dev/null; then
    debian=1 arch= admins=sudo files=(common-auth common-password)
    put() { dpkg -i "$(ls /src/dist/sapa_*_amd64.deb | tail -1)" >/tmp/package.log 2>&1 || { cat /tmp/package.log; exit 1; }; }
    take_away() { dpkg -P sapa >/tmp/package.log 2>&1 || { cat /tmp/package.log; exit 1; }; }
elif command -v pacman >/dev/null; then
    debian= arch=1 admins=wheel files=(system-auth)
    put() { pacman -U --noconfirm "$(ls /src/dist/sapa-*.pkg.tar.zst | tail -1)" >/tmp/package.log 2>&1 || { cat /tmp/package.log; exit 1; }; }
    take_away() { pacman -R --noconfirm sapa >/tmp/package.log 2>&1 || { cat /tmp/package.log; exit 1; }; }
    command -v pamtester >/dev/null || install -m755 /src/tests/pamtester /usr/local/bin/
else
    debian= arch= admins=wheel files=(system-auth password-auth postlogin)
    put() { rpm -U --force --nosignature "$(ls /src/dist/sapa-*.x86_64.rpm | tail -1)" >/tmp/package.log 2>&1 || { cat /tmp/package.log; exit 1; }; }
    take_away() { rpm -e sapa >/tmp/package.log 2>&1 || { cat /tmp/package.log; exit 1; }; }
fi
step() { echo; echo "== $*"; }
fail() { echo "FAILED: $*" >&2; exit 1; }
hexed() { printf %s "$1" | od -An -tx1 | tr -d ' \n'; }

step "install"
put
cat /tmp/package.log
sapa --version
! grep -rq pam_sapa /etc/pam.d/ || fail "installing alone must not touch logins"
mkdir /tmp/before; for f in "${files[@]}"; do cp "/etc/pam.d/$f" /tmp/before/; done

step "switch on"
useradd -m -s /bin/bash budi
echo 'budi:right horse' | chpasswd
usermod -aG $admins budi
helper() { (umask 000; echo "$2" | PKEXEC_UID=$(id -u "$1") sapa helper); }
python3 -c "$budis_faces"
helper budi '{"cmd":"enable"}' | grep -q '"enabled":true' || fail "$(helper budi '{"cmd":"enable"}')"
rm -r /var/lib/sapa/faces
grep -E '^-?auth.*pam_' "/etc/pam.d/${files[0]}"
[ "$(grep -nE '^-?auth.*pam_sapa.so' "/etc/pam.d/${files[0]}" | head -1 | cut -d: -f1)" -lt "$(grep -n '^auth.*pam_unix.so' "/etc/pam.d/${files[0]}" | cut -d: -f1)" ] || fail "face must come before the password"

# Same layout as gdm-password on Arch, Fedora and Ubuntu.
[ ! "$arch" ] || cat > /etc/pam.d/gdm-password <<'P'
auth      include      system-local-login
-auth     optional     pam_gnome_keyring.so
account   include      system-local-login
password  include      system-local-login
-password optional     pam_gnome_keyring.so use_authtok
session   include      system-local-login
-session  optional     pam_gnome_keyring.so auto_start
P
[ "$debian$arch" ] || cat > /etc/pam.d/gdm-password <<'P'
auth     substack     password-auth
auth     optional     pam_gnome_keyring.so
auth     include      postlogin
account  required     pam_nologin.so
account  include      password-auth
password substack     password-auth
-password optional    pam_gnome_keyring.so use_authtok
session  include      password-auth
session  optional     pam_gnome_keyring.so auto_start
session  include      postlogin
P
[ ! "$debian" ] || cat > /etc/pam.d/gdm-password <<'P'
auth    requisite       pam_nologin.so
@include common-auth
auth    optional        pam_gnome_keyring.so
@include common-account
session optional        pam_gnome_keyring.so auto_start
P
fake() { pkill -f fake-service.py || true; rm -f /tmp/requests; if [ "$1" != none ]; then python3 /src/tests/fake-service.py "$@" & sleep 0.5; fi; }
# Login programs go on to the account only after the password was right.
login() { pamtester gdm-password budi authenticate acct_mgmt; }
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
as_budi 'sudo -k; sudo -n true </dev/null' || fail "sudo -n does not ask, so AI agents cannot"

step "the module waits while a person is asked"
fake ask
as_budi 'sudo -k; sudo -n true </dev/null' || fail "gave up too early"

step "face refused: password works and is reported once"
fake no
echo 'right horse' | login
! echo 'wrong' | login || fail "wrong password accepted"
[ "$(grep -c '^PASS' /tmp/requests)" = 1 ] || fail "exactly one accepted password expected"
grep -q "^PASS.gdm-password.budi.$(hexed 'right horse')$" /tmp/requests || fail "password not passed on"

step "a password lifts the lock after wrong faces in sudo too, a wrong one does not"
fake no
! as_budi 'sudo -k; echo wrong | sudo -S true' || fail "wrong password accepted"
! grep -q '^PASS' /tmp/requests || fail "wrong password reported"
# Arch locks an account after three wrong passwords, and this test has typed that many by now.
[ ! "$arch" ] || faillock --user budi --reset
as_budi 'sudo -k; echo "right horse" | sudo -S true'
grep -q '^PASS.sudo.budi' /tmp/requests || fail "accepted password not reported"
# Programs such as cron look at the account without any login.
rm /tmp/requests
pamtester sudo budi acct_mgmt
! grep -q '^PASS' /tmp/requests 2>/dev/null || fail "reported without a login"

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
python3 -c "$budis_faces"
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

step "a careless umask does not open the settings to everyone"
rm -rf /etc/sapa /var/lib/sapa
helper budi '{"cmd":"config","config":{"admin":false}}' >/dev/null
[ "$(stat -c '%a %U' /etc/sapa)" = "755 root" ] && [ "$(stat -c %a /etc/sapa/config.json)" = 644 ] || fail "$(ls -la /etc/sapa)"

step "an account without administrator rights cannot change shared settings"
for r in '{"cmd":"config","config":{"admin":true}}' '{"cmd":"disable"}' '{"cmd":"enable"}' '{"cmd":"scan"}'; do
    helper ani "$r" | grep -q "An administrator has to do it" || fail "$r"
done
grep -q '"admin": false' /etc/sapa/config.json || fail "setting changed"

step "sudo -n asks only while agents may"
agents() { helper budi "{\"cmd\":\"config\",\"config\":{\"programs\":$1}}" >/dev/null; }
agents true
[ "$(stat -c '%a %U' /etc/sudoers.d/sapa)" = "440 root" ] || fail "$(ls -la /etc/sudoers.d)"
visudo -cf /etc/sudoers.d/sapa || fail "sudo does not understand it"
agents false
[ ! -e /etc/sudoers.d/sapa ] || fail "sudo still asks"
helper budi '{"cmd":"config","config":{"admin":false}}' >/dev/null
[ ! -e /etc/sudoers.d/sapa ] || fail "sudo asks although administrator rights are off"
grep -q pam_sapa.so "/etc/pam.d/${files[0]}" || fail "switched off"
helper budi '{"cmd":"status"}' | grep -q '"admin":true' || fail "budi is an administrator"
[ "$debian" ] || return 0

step "an upgrade from 0.1 repairs directories and keeps switches and the stored password"
uid=$(id -u budi)
echo '{"strictness":"strict","login":true,"sudo":false,"apps":true}' > /etc/sapa/config.json
mkdir -p /var/lib/sapa/vault
printf 'right horse' | systemd-creds encrypt --with-key=host --name="sapa-$uid" - "/var/lib/sapa/vault/$uid.cred" 2>/dev/null
chmod 777 /etc/sapa /var/lib/sapa
ln -s /etc/passwd /etc/sapa/planted; install -d -o ani /var/lib/sapa/faces
put
[ "$(stat -c %a /etc/sapa) $(stat -c %a /var/lib/sapa)" = "755 700" ] || fail "modes not repaired"
[ ! -e /etc/sapa/planted ] && [ ! -e /var/lib/sapa/faces ] || fail "planted files survive"
grep -q '"admin": false' /etc/sapa/config.json && grep -q '"strict"' /etc/sapa/config.json || fail "$(cat /etc/sapa/config.json)"
[ "$(ls /var/lib/sapa/vault)" = "$uid-budi.cred" ] || fail "$(ls /var/lib/sapa/vault; cat /tmp/package.log)"
name=$(printf budi | od -An -tx1 | tr -d ' \n')
[ "$(systemd-creds decrypt --name="sapa-$uid-$name" "/var/lib/sapa/vault/$uid-budi.cred" - 2>/dev/null)" = "right horse" ] || fail "password lost"
}

# Only Arch: the lines in the file every login reads.
part_lines() {
file=/etc/pam.d/system-auth
grep pam_sapa $file
[ "$(stat -c '%a %U' $file)" = "644 root" ] || fail "$(ls -l $file)"

step "an update keeps the switches"
python3 -c "$budis_faces"
helper budi '{"cmd":"config","config":{"admin":false}}' >/dev/null
cp $file /tmp/on
put
cmp /tmp/on $file && grep -q '"admin": false' /etc/sapa/config.json || fail "update changed the settings"

step "switching off leaves the file as it was"
helper budi '{"cmd":"disable"}' | grep -q '"enabled":false' || fail "still on"
cmp /tmp/before/system-auth $file || fail "file changed"
pacman -Qkk pambase

step "it refuses files it does not know, and ones that require a second step"
for change in 's/^auth  *optional .*pam_permit/auth required pam_debug.so\n&/' 's/^auth.*pam_unix.so.*/auth include other/' 's/^auth.*pam_permit.*//'; do
    sed "$change" /tmp/before/system-auth > $file
    cp $file /tmp/mine
    helper budi '{"cmd":"enable"}' | grep -q "leaves it alone" || fail "changed anyway: $change"
    cmp /tmp/mine $file || fail "file changed: $change"
done
cat /tmp/before/system-auth > $file
}

# Only Fedora and Red Hat: the login profile that authselect keeps.
part_profile() {
[ -z "$arch" ] || { part_lines; return; }
[ -z "$debian" ] || return 0
base=/usr/share/authselect/default/local
on() { grep -q '^auth.*pam_sapa' /etc/pam.d/system-auth && grep -q '^auth.*pam_sapa' /etc/pam.d/password-auth; }

step "authselect stays in charge"
authselect check
[ "$(authselect current --raw | cut -d' ' -f1)" = custom/sapa ] || fail "$(authselect current)"
authselect enable-feature with-faillock >/dev/null
on && grep -q 'pam_faillock.so preauth' /etc/pam.d/system-auth || fail "features no longer work"

step "a required security key switches the face off"
authselect enable-feature with-pam-u2f-2fa >/dev/null
! grep -rq pam_sapa /etc/authselect/system-auth /etc/authselect/password-auth || fail "a face would replace the key"
authselect disable-feature with-pam-u2f-2fa >/dev/null
on || fail "face not back"

step "an update of authselect is taken over"
echo "# new in this version" >> $base/system-auth
sapa refresh
grep -q "new in this version" /etc/pam.d/system-auth && on || fail "$(cat /etc/pam.d/system-auth)"

step "an update of Sapa keeps the switches"
python3 -c "$budis_faces"
helper budi '{"cmd":"config","config":{"admin":false}}' >/dev/null
put
on && grep -q '"admin": false' /etc/sapa/config.json || fail "update changed the settings"
authselect check

step "switching off gives back the old profile with today's features"
helper budi '{"cmd":"disable"}' | grep -q '"enabled":false' || fail "still on"
authselect current --raw
authselect current --raw | grep -q '^local.*with-faillock' || fail "wrong profile"
[ ! -e /etc/authselect/custom/sapa ] || fail "profile left behind"

step "it refuses when a security key is required or the files are not authselect's"
authselect enable-feature with-pam-u2f-2fa >/dev/null
helper budi '{"cmd":"enable"}' | grep -q "requires a smart card or a security key" || fail "switched on"
[ "$(authselect current --raw | cut -d' ' -f1)" = local ] && [ ! -e /etc/authselect/custom/sapa ] || fail "not undone"
authselect disable-feature with-pam-u2f-2fa >/dev/null
cp /etc/authselect/system-auth /tmp/managed
echo "auth optional pam_debug.so" >> /etc/authselect/system-auth
helper budi '{"cmd":"enable"}' | grep -q "edited by hand" || fail "overwrote changes made by hand"
grep -q pam_debug /etc/pam.d/system-auth || fail "lost changes made by hand"
cat /tmp/managed > /etc/authselect/system-auth
authselect opt-out >/dev/null
helper budi '{"cmd":"enable"}' | grep -q "not managed by authselect" || fail "touched files it does not manage"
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

step "password change is passed on"
fake no
printf 'new longer horse 42\nnew longer horse 42\n' | pamtester passwd budi chauthtok || echo 'budi:new longer horse 42' | chpasswd
grep -q "PASS.*$(hexed 'new longer horse 42')" /tmp/requests || fail "new password not passed on"
}

part_removal() {
step "removal restores the login files"
mkdir -p /etc/sapa /var/lib/sapa/faces
fake none
take_away
for f in "${files[@]}"; do cmp "/tmp/before/$f" "/etc/pam.d/$f"; done
echo 'right horse' | pamtester gdm-password budi authenticate
[ ! -e /etc/sapa ] && [ ! -e /var/lib/sapa ] && [ ! -e /etc/sudoers.d/sapa ] || fail "files left behind"
}

for part in "${@:-auth origin settings profile timeout keyring removal}"; do for p in $part; do "part_$p"; done; done
echo; echo "PASSED: ${*:-everything} on $(. /etc/os-release; echo "$PRETTY_NAME")"
