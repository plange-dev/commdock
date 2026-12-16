#!/bin/sh
set -e
cd "$(dirname "$0")/.."
cargo build --release --locked
V=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
A=$(dpkg --print-architecture)
LIBC=$(dpkg-query -W -f '${Version}' libc6 | cut -d- -f1)
D=$(mktemp -d); chmod 755 "$D"
install -Dm755 "${CARGO_TARGET_DIR:-target}/release/commdock" "$D/usr/bin/commdock"
install -Dm644 packaging/commdock.desktop "$D/usr/share/applications/commdock.desktop"
install -Dm644 packaging/commdock.svg "$D/usr/share/icons/hicolor/scalable/apps/commdock.svg"
install -Dm644 README.md "$D/usr/share/doc/commdock/README.md"
install -Dm644 README.de.md "$D/usr/share/doc/commdock/README.de.md"
install -Dm644 LICENSE "$D/usr/share/doc/commdock/copyright"
python3 packaging/licenses.py | gzip -9n > "$D/usr/share/doc/commdock/THIRD-PARTY.txt.gz"
mkdir "$D/DEBIAN"
cat > "$D/DEBIAN/control" <<C
Package: commdock
Version: $V
Architecture: $A
Maintainer: plange-dev <6079341+plange-dev@users.noreply.github.com>
Homepage: https://github.com/plange-dev/commdock
Section: net
Priority: optional
Depends: libc6 (>= $LIBC), libgcc-s1, libnotify-bin
Suggests: google-chrome-stable | microsoft-edge-stable, gnome-shell-extension-appindicator
Description: Teams im Web als App mit Tray-Symbol
 Oeffnet die offizielle Teams-Webseite in Chrome oder Edge in einem eigenen
 Fenster und ergaenzt Tray-Symbol, Autostart und Besprechungslinks.
C
dpkg-deb --root-owner-group --build "$D" "commdock_${V}_${A}.deb"
rm -r "$D"
