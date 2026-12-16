# CommDock

[English](README.md)

Öffnet die offizielle Teams-Webseite unter Ubuntu als eigene App mit Tray-Symbol. Geschrieben in Rust.
Ein eigenständiges Projekt, nicht von Microsoft und nicht mit Microsoft verbunden.

Die Seite selbst läuft in Google Chrome oder Microsoft Edge, weil Anrufe und Besprechungen dort unterstützt werden.
Was Teams im Web kann, kann deshalb auch CommDock, aber nicht mehr.

> **Frühe Version:** Fenster, Tray und Kontowechsel sind automatisiert getestet, Anmeldung und Anrufe mit einem echten Konto noch nicht.

## Installieren (Ubuntu ab 22.04, Intel/AMD)

1. Google Chrome oder Microsoft Edge als `.deb` installieren. Das Chromium aus dem Snap Store reicht nicht.
2. Unter [Releases](https://github.com/plange-dev/commdock/releases/latest) die Datei `commdock_amd64.deb` herunterladen und im Download-Ordner ausführen:
   `sudo apt install ./commdock_amd64.deb`
3. „CommDock“ öffnen und auf der Microsoft-Seite anmelden.
4. Benachrichtigungen, Mikrofon und Kamera erlauben, wenn der Browser danach fragt.

## Bedienung

- **Fenster schließen (X):** Die App bleibt im Tray. Die Seite wird dabei neu geladen, ein laufender Anruf endet also.
- **Anruf läuft und das Fenster soll weg:** im Tray-Menü „In den Tray“ wählen. Das lädt nichts neu.
- **Tray-Menü:** Ungelesene, Öffnen, Kontotyp, Autostart, Neu laden, Beenden
- **Roter Punkt:** Es gibt Ungelesenes. Die Zahl liest die App aus dem Fenstertitel, sonst nichts.
- **Besprechungslinks** (`msteams:`) öffnen in einem zweiten Fenster.

## Wenn etwas hakt

- **Kein Tray-Symbol:** Ubuntu braucht die Erweiterung „AppIndicators“, normalerweise ist sie vorinstalliert.
  `sudo apt install gnome-shell-extension-appindicator`, dann neu anmelden. Ohne Tray beendet das X die App.
- **Unscharfe Schrift** bei krummer Skalierung unter Wayland: Stell die Anzeige auf 100 oder 200 Prozent.
- **Abmelden und alles löschen:** App beenden, dann `~/.local/share/commdock` löschen.

## Datenschutz

Die Anmeldung läuft nur zwischen Browser und Microsoft. CommDock sieht weder Passwort noch Nachrichten.
Jedes Konto hat ein eigenes Browserprofil, getrennt von deinem normalen Browser.

## Selbst bauen

    sudo apt install build-essential
    cargo build --release          # Programm
    packaging/build-deb.sh         # Ubuntu-Paket

## Branches und Versionen

| Branch | Inhalt | Version |
|---|---|---|
| `main` | stabil, daraus entstehen die Releases | startet mit 1.0.0 |
| `nightly` | neue Änderungen zum Testen | immer genau eine Version höher als `main` |

Gezählt wird 1.0.1 bis 1.0.9, danach kommt 1.1.0. Pakete zum Testen liegen unter **Actions** beim jeweiligen Lauf.

### Änderungen übernehmen

1. Auf `nightly` arbeiten und testen.
2. Pull Request von `nightly` nach `main` öffnen und mit **Create a merge commit** übernehmen.
3. Unter **Releases** eine Version mit dem Tag der neuen `main`-Version anlegen, zum Beispiel `v1.0.1`. GitHub hängt das Paket selbst an.
4. `nightly` auf die nächste Version setzen:

        git checkout nightly && git pull && git fetch origin
        git merge origin/main
        packaging/version.sh bump
        git commit -am "nightly: nächste Version" && git push

## Maintainer

[@plange-dev](https://github.com/plange-dev) entwickelt und betreut CommDock. Fehler und Wünsche bitte als [Issue](https://github.com/plange-dev/commdock/issues) melden.

## Lizenz

MIT, siehe `LICENSE`. Microsoft und Microsoft Teams sind Marken der Microsoft-Unternehmensgruppe.
