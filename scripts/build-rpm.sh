#!/bin/sh
# Builds dist/sapa-VERSION-1.x86_64.rpm from an existing release build.
set -eu
cd "$(dirname "$0")/.."
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
top=$(mktemp -d)
trap 'rm -rf "$top"' EXIT
root=$top/root

scripts/tree.sh "$root" /usr/lib64/security
install -Dm644 packaging/sapa.cil "$root/usr/share/selinux/packages/targeted/sapa.cil"
install -Dm644 packaging/copyright "$root/usr/share/licenses/sapa/copyright"

rpmbuild -bb --quiet --target x86_64 \
    --define "version $version" --define "root $root" \
    --define "_topdir $top/build" --define "_binary_payload w19.zstdio" \
    packaging/sapa.spec
mkdir -p dist
cp "$top"/build/RPMS/x86_64/sapa-*.rpm dist/
