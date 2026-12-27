#!/bin/sh
# Builds dist/sapa_VERSION_amd64.deb from an existing release build.
set -eu
cd "$(dirname "$0")/.."
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
bin=${CARGO_TARGET_DIR:-target}/release
root=$(mktemp -d)
trap 'rm -rf "$root"' EXIT
chmod 755 "$root"

install -Dm755 "$bin/sapa" "$root/usr/bin/sapa"
install -Dm755 app/sapa-setup "$root/usr/bin/sapa-setup"
install -Dm644 "$bin/libpam_sapa.so" "$root/usr/lib/x86_64-linux-gnu/security/pam_sapa.so"
install -Dm644 models/yunet.onnx "$root/usr/share/sapa/models/yunet.onnx"
install -Dm644 models/sface.onnx "$root/usr/share/sapa/models/sface.onnx"
install -Dm644 packaging/pam-config "$root/usr/share/pam-configs/sapa"
install -Dm644 packaging/pam-config-password "$root/usr/share/pam-configs/sapa-password"
install -Dm644 packaging/sapa.socket "$root/usr/lib/systemd/system/sapa.socket"
install -Dm644 packaging/sapa.service "$root/usr/lib/systemd/system/sapa.service"
install -Dm644 packaging/dev.azvya.Sapa.desktop "$root/usr/share/applications/dev.azvya.Sapa.desktop"
install -Dm644 packaging/dev.azvya.Sapa.svg "$root/usr/share/icons/hicolor/scalable/apps/dev.azvya.Sapa.svg"
install -Dm644 packaging/dev.azvya.sapa.policy "$root/usr/share/polkit-1/actions/dev.azvya.sapa.policy"
install -Dm644 packaging/copyright "$root/usr/share/doc/sapa/copyright"
install -d -m755 "$root/etc/sapa"
install -d -m700 "$root/var/lib/sapa"
mkdir -p "$root/DEBIAN"
for f in postinst prerm postrm; do install -m755 "packaging/$f" "$root/DEBIAN/$f"; done

# The oldest glibc that has every symbol the binaries use.
glibc=$(objdump -T "$bin/sapa" "$bin/libpam_sapa.so" | grep -o 'GLIBC_[0-9.]*' | sort -uV | tail -1 | cut -d_ -f2)
cat > "$root/DEBIAN/control" <<C
Package: sapa
Version: $version
Architecture: amd64
Maintainer: azvyae <azvyae@users.noreply.github.com>
Installed-Size: $(du -sk "$root/usr" | cut -f1)
Depends: libc6 (>= $glibc), libgcc-s1, libpam0g, libpam-runtime (>= 1.5), libpam-modules-bin, systemd (>= 254), pkexec | policykit-1, python3 (>= 3.10), python3-gi, gir1.2-gtk-4.0, gir1.2-adw-1 (>= 1.4)
Recommends: libtss2-esys-3.0.2-0t64 | libtss2-esys-3.0.2-0, libtss2-rc0t64 | libtss2-rc0, libtss2-mu-4.0.1-0t64 | libtss2-mu0
Conflicts: howdy
Section: admin
Priority: optional
Homepage: https://github.com/azvyae/sapa
Description: Face unlock with Windows Hello infrared cameras
 Finds the laptop's infrared camera, switches its light on through the
 documented Windows Hello control, and uses it for login, the lock screen,
 sudo and app prompts. Can open the keyring at login as well.
C
mkdir -p dist
dpkg-deb --root-owner-group -Zxz --build "$root" "dist/sapa_${version}_amd64.deb"
