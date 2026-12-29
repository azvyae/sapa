#!/bin/sh
# Lays out the files every package has.   Usage: scripts/tree.sh FOLDER PAM-MODULE-FOLDER
set -eu
root=$1 pam=$2
cd "$(dirname "$0")/.."
bin=${CARGO_TARGET_DIR:-target}/release
install -Dm755 "$bin/sapa" "$root/usr/bin/sapa"
install -Dm755 app/sapa-setup "$root/usr/bin/sapa-setup"
install -Dm755 app/sapa-window "$root/usr/share/sapa/window"
install -Dm755 "$bin/libpam_sapa.so" "$root$pam/pam_sapa.so"
install -Dm644 models/yunet.onnx "$root/usr/share/sapa/models/yunet.onnx"
install -Dm644 models/sface.onnx "$root/usr/share/sapa/models/sface.onnx"
install -Dm644 packaging/sapa.socket "$root/usr/lib/systemd/system/sapa.socket"
install -Dm644 packaging/sapa.service "$root/usr/lib/systemd/system/sapa.service"
install -Dm644 packaging/sapa-window.socket "$root/usr/lib/systemd/system/sapa-window.socket"
install -Dm644 packaging/sapa-window@.service "$root/usr/lib/systemd/system/sapa-window@.service"
install -Dm644 packaging/dev.azvya.Sapa.desktop "$root/usr/share/applications/dev.azvya.Sapa.desktop"
install -Dm644 packaging/dev.azvya.Sapa.svg "$root/usr/share/icons/hicolor/scalable/apps/dev.azvya.Sapa.svg"
install -Dm644 packaging/dev.azvya.sapa.policy "$root/usr/share/polkit-1/actions/dev.azvya.sapa.policy"
install -d -m755 "$root/etc/sapa"
install -d -m700 "$root/var/lib/sapa"
