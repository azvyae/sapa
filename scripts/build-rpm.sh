#!/bin/sh
# Builds dist/sapa-VERSION-1.x86_64.rpm from an existing release build.
set -eu
cd "$(dirname "$0")/.."
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
bin=${CARGO_TARGET_DIR:-target}/release
top=$(mktemp -d)
trap 'rm -rf "$top"' EXIT
root=$top/root

install -Dm755 "$bin/sapa" "$root/usr/bin/sapa"
install -Dm755 app/sapa-setup "$root/usr/bin/sapa-setup"
install -Dm755 "$bin/libpam_sapa.so" "$root/usr/lib64/security/pam_sapa.so"
install -Dm644 models/yunet.onnx "$root/usr/share/sapa/models/yunet.onnx"
install -Dm644 models/sface.onnx "$root/usr/share/sapa/models/sface.onnx"
install -Dm644 packaging/sapa.socket "$root/usr/lib/systemd/system/sapa.socket"
install -Dm644 packaging/sapa.service "$root/usr/lib/systemd/system/sapa.service"
install -Dm644 packaging/dev.azvya.Sapa.desktop "$root/usr/share/applications/dev.azvya.Sapa.desktop"
install -Dm644 packaging/dev.azvya.Sapa.svg "$root/usr/share/icons/hicolor/scalable/apps/dev.azvya.Sapa.svg"
install -Dm644 packaging/dev.azvya.sapa.policy "$root/usr/share/polkit-1/actions/dev.azvya.sapa.policy"
install -Dm644 packaging/sapa.cil "$root/usr/share/selinux/packages/targeted/sapa.cil"
install -Dm644 packaging/copyright "$root/usr/share/licenses/sapa/copyright"
install -d "$root/etc/sapa" "$root/var/lib/sapa"

rpmbuild -bb --quiet --target x86_64 \
    --define "version $version" --define "root $root" \
    --define "_topdir $top/build" --define "_binary_payload w19.zstdio" \
    packaging/sapa.spec
mkdir -p dist
cp "$top"/build/RPMS/x86_64/sapa-*.rpm dist/
