#!/bin/bash
# Checks the SELinux rules on a real Fedora: real console login, real app prompt, enforcing policy.
# Usage: tests/selinux.sh FEDORA-CLOUD-IMAGE.qcow2   (needs KVM, 2 GB of memory and dist/*.rpm)
set -euo pipefail
cd "$(dirname "$0")/.."
image=$(realpath "$1")
box=$(mktemp -d -p "${TMPDIR:-/var/tmp}")
trap 'kill $(jobs -p) 2>/dev/null; wait 2>/dev/null; rm -rf "$box"' EXIT
fail() { echo "FAILED: $*" >&2; inside 'sudo ausearch --input-logs -m avc -ts boot 2>/dev/null | grep -a denied | tail -5; sudo journalctl -u sapa -n 5 --no-pager -o cat' || tail -5 "$box/console" || true; exit 1; }

ssh-keygen -qt ed25519 -N '' -f "$box/key"
mkdir "$box/seed"
echo 'instance-id: sapa' > "$box/seed/meta-data"
touch "$box/seed/vendor-data"
cat > "$box/seed/user-data" <<C
#cloud-config
users:
  - name: tester
    sudo: ALL=(ALL) NOPASSWD:ALL
    ssh_authorized_keys: ["$(cat "$box/key.pub")"]
C
python3 -I -m http.server -b 127.0.0.1 -d "$box/seed" 8471 >/dev/null 2>&1 &
qemu-img create -qf qcow2 -b "$image" -F qcow2 "$box/disk.qcow2" 8G
qemu-system-x86_64 -enable-kvm -cpu host -smp 2 -m 2048 -display none -vga std -serial "file:$box/console" \
    -drive "file=$box/disk.qcow2,if=virtio" -nic user,model=virtio,hostfwd=tcp:127.0.0.1:2247-:22 \
    -smbios 'type=1,serial=ds=nocloud;s=http://10.0.2.2:8471/' -monitor "unix:$box/monitor,server,nowait" &
inside() { ssh -i "$box/key" -p 2247 -o StrictHostKeyChecking=no -o UserKnownHostsFile=/dev/null -o LogLevel=ERROR -o ConnectTimeout=3 tester@127.0.0.1 "$@"; }
for _ in $(seq 60); do inside true 2>/dev/null && break; sleep 2; done
inside true || fail "the machine did not start"
[ "$(inside getenforce)" = Enforcing ] || fail "SELinux is not enforcing"

inside 'cat > /tmp/sapa.rpm' < "$(ls dist/sapa-*.x86_64.rpm | tail -1)"
inside 'cat > /tmp/face.json' < crates/sapa/tests/fixtures/face.opencv.json
echo "== install"
inside 'sudo dnf install -yq --setopt=install_weak_deps=False /tmp/sapa.rpm audit 2>&1 | tail -3'
inside 'ls -Zd /run/sapa /run/sapa/sapa.sock' | tee "$box/labels"
[ "$(grep -c sapa_run_t "$box/labels")" = 2 ] || fail "wrong labels"

# A plain account with a face on file. There is no camera, so a check that reaches the service
# ends as "not recognised", and one from a remote login as "refused".
inside "sudo bash -s" <<'I'
set -e
useradd -m budi
echo 'budi:right horse' | chpasswd
usermod -aG wheel budi
mkdir -m700 -p /var/lib/sapa/faces
python3 -c "import json; json.dump({'user': 'budi', 'looks': [{'label': 'x', 'created': 1, 'samples': [json.load(open('/tmp/face.json'))]}]}, open('/var/lib/sapa/faces/%d.json' % $(id -u budi), 'w'))"
SUDO_UID=$(id -u budi) sapa on
authselect current --raw
install -d -m700 -o budi -g budi /home/budi/.ssh
install -m600 -o budi -g budi /home/tester/.ssh/authorized_keys /home/budi/.ssh/
restorecon -R /home/budi/.ssh
I
said() { for _ in $(seq 20); do inside "sudo journalctl -u sapa -o cat --no-pager" | grep -a "$1" && return; sleep 0.5; done; fail "the service was not asked: $1"; }

echo "== text console"
type_in() { python3 -I - "$box/monitor" "$1" <<'P'
import socket, sys, time
s = socket.socket(socket.AF_UNIX); s.connect(sys.argv[1])
for c in sys.argv[2]:
    s.sendall(("sendkey %s\n" % {"\n": "ret", " ": "spc"}.get(c, c)).encode())
    # It echoes every letter and stops listening when nobody reads that.
    time.sleep(0.15); s.recv(65536)
P
}
inside sudo systemctl start getty@tty1
sleep 2
type_in $'budi\n'
said "login: budi not recognised"
sleep 2
type_in $'right horse\n'
for _ in $(seq 20); do inside loginctl list-sessions --no-legend | grep -q 'budi.*tty1' && break; sleep 0.5; done
inside loginctl list-sessions --no-legend | grep 'budi.*tty1' || fail "the password no longer works"

echo "== app prompt"
echo | ssh -tt -i "$box/key" -p 2247 -o StrictHostKeyChecking=no -o UserKnownHostsFile=/dev/null -o LogLevel=ERROR budi@127.0.0.1 'timeout 5 pkexec true' >/dev/null 2>&1 || true
said "polkit-1: refused to check budi"

echo "== login screens"
# The same request from the domain GDM, SDDM and LightDM run in, and from one that has no business here.
inside 'cat > /tmp/probe.cil; sudo semodule -i /tmp/probe.cil' <<'C'
(typeattribute probe)
(typeattributeset probe (xdm_t httpd_t))
(allow init_t probe (process (transition siginh rlimitinh noatsecure)))
(allow probe bin_t (file (entrypoint execute map read open getattr)))
C
probe() { inside "sudo systemd-run -q --pipe --wait -p SELinuxContext=system_u:system_r:$1:s0 python3 -Ic 'import socket; s = socket.socket(socket.AF_UNIX); s.connect(\"/run/sapa/sapa.sock\"); s.sendall(b\"AUTH\\tgdm-password\\tbudi\\t0\\t0\\n\"); print(s.recv(99).decode().split()[0])'" 2>&1 | tail -1 || true; }
[[ $(probe xdm_t) == WAIT ]] || fail "a login screen cannot reach the service: $(probe xdm_t)"
[[ $(probe httpd_t) == *"Permission denied"* ]] || fail "a web server can reach the service: $(probe httpd_t)"

echo "== nothing was denied"
! inside 'sudo ausearch --input-logs -m avc -ts boot 2>/dev/null' | grep -a denied | grep -a sapa | grep -av httpd_t || fail "SELinux denied something"

echo "== removal"
inside 'sudo dnf remove -yq sapa 2>&1 | tail -3; ! sudo semodule -l | grep -x sapa && ! grep -rq pam_sapa /etc/pam.d/ && [ ! -e /var/lib/sapa ] && authselect current --raw' || fail "something was left behind"
echo "PASSED: SELinux on $(inside '. /etc/os-release; echo $PRETTY_NAME')"
