#!/bin/bash
# Builds dist/sapa-VERSION-1-x86_64.pkg.tar.zst from an existing release build. Needs makepkg, so
# elsewhere than on Arch Linux run it in a container, as .github/workflows/ci.yml does.
set -euo pipefail
cd "$(dirname "$0")/.."
SAPA_VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
top=$(mktemp -d)
trap 'rm -rf "$top"' EXIT
export SAPA_VERSION SAPA_TREE=$top/tree PKGDEST=$top/out PACKAGER="azvyae <azvyae@users.noreply.github.com>"
scripts/tree.sh "$SAPA_TREE" /usr/lib/security
install -Dm644 packaging/copyright "$SAPA_TREE/usr/share/licenses/sapa/copyright"
mkdir "$top/build" "$PKGDEST"
cp packaging/PKGBUILD packaging/sapa.install "$top/build/"
make=(makepkg --nodeps --noconfirm)
if [ "$(id -u)" = 0 ]; then
    # makepkg refuses to run as root.
    chown -R nobody "$top" && chmod 755 "$top"
    make=(setpriv --reuid=nobody --clear-groups env HOME="$top" "${make[@]}")
fi
(cd "$top/build" && "${make[@]}")
mkdir -p dist
cp "$PKGDEST"/sapa-*.pkg.tar.zst dist/
