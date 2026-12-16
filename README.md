# CommDock

[Deutsch](README.de.md)

An unofficial Microsoft Teams client for Linux, written in Rust. It opens the official Teams web app in its own window and adds a system tray icon, autostart and meeting links.

CommDock is an independent project. It is not made by, affiliated with or endorsed by Microsoft.

> **Early version:** Windows, tray and account switching are covered by automated tests. Signing in and calling with a real account have not been tested yet.

## Features

- **System tray:** hide and restore the window, with a red dot and a count for unread messages
- **Autostart:** start hidden in the tray when you log in
- **Two accounts:** switch between work or school and personal, each with its own browser profile
- **Meeting links:** `msteams:` links open in a second window, so a running call is not interrupted

The page itself runs in Google Chrome or Microsoft Edge, because calls and meetings are supported there. CommDock can do what Teams on the web can do, but no more than that.

## Install (Ubuntu 22.04 or later, Intel/AMD)

1. Install Google Chrome or Microsoft Edge as a `.deb` package. Chromium from the Snap Store does not work.
2. Download `commdock_amd64.deb` from [Releases](https://github.com/plange-dev/commdock/releases/latest) and run this in your download folder:
   `sudo apt install ./commdock_amd64.deb`
3. Open CommDock and sign in on the Microsoft page.
4. Allow notifications, microphone and camera when the browser asks.

The app menu is currently in German. The entries are translated below.

## Usage

| Tray menu | Meaning |
|---|---|
| Öffnen / In den Tray | Open / hide in the tray |
| Arbeit oder Schule / Privates Konto | Work or school / personal account |
| Beim Anmelden starten | Start at login |
| Neu laden | Reload |
| Beenden | Quit |

**Closing the window ends a running call.** The app stays in the tray, but the page is reloaded. To hide the window during a call, choose "In den Tray" from the tray menu.

## Troubleshooting

- **No tray icon:** Ubuntu needs the AppIndicators extension, which is normally preinstalled.
  Run `sudo apt install gnome-shell-extension-appindicator`, then log out and back in. Without a tray, closing the window quits the app.
- **Blurry text** with fractional scaling on Wayland: set the display scale to 100 or 200 percent.
- **Remove all data:** quit the app, then delete `~/.local/share/commdock`.

## Privacy

Signing in happens only between the browser and Microsoft. CommDock sees neither your password nor your messages. It reads the unread count from the window title and nothing else.

## Build from source

You need a current Rust toolchain from [rustup.rs](https://rustup.rs).

    sudo apt install build-essential
    cargo build --release          # program
    packaging/build-deb.sh         # Ubuntu package

## Branches and versions

| Branch | Content | Version |
|---|---|---|
| `main` | stable, used for releases | started at 1.0.0 |
| `nightly` | new changes for testing | always exactly one version ahead of `main` |

Versions count from 1.0.1 to 1.0.9, followed by 1.1.0. The release steps are described in the [German README](README.de.md#branches-und-versionen).

## Maintainer

CommDock is developed and maintained by [@plange-dev](https://github.com/plange-dev). Please report bugs and ideas as an [issue](https://github.com/plange-dev/commdock/issues). Pull requests go to `nightly`.

## License

MIT, see [LICENSE](LICENSE). Microsoft and Microsoft Teams are trademarks of the Microsoft group of companies.
