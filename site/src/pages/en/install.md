## After installing

1. Open **Sapa** from the app menu.
2. The app looks for the infrared camera and switches its light on.
3. Look at the camera until your face is learned, then try the test.
4. If Chrome and other apps should stop asking for a password, store your login password for the keyring.
5. Switch face unlock on. Only now does your login change.

Prefer the terminal? The order is `sudo sapa scan`, `sudo sapa add`, `sudo sapa test`, then `sudo sapa on`.

## What you need

- A laptop with a Windows Hello infrared camera connected over USB. See the [list of laptops](/en/laptops).
- A 64-bit Intel or AMD processor.
- Ubuntu 24.04, Debian 13, Fedora 44 or Red Hat Enterprise Linux 10, or anything newer. Arch Linux works too.

On Fedora, Red Hat and Arch we tested logins, `sudo`, admin prompts and the keyring, but not yet with a real camera. If you try it, please [tell us how it went](https://github.com/azvyae/sapa/issues/new?template=device.yml).

## Check your download

Every release carries proof that GitHub built it from the public code. With the `gh` tool:

```sh
gh attestation verify sapa_*_amd64.deb --repo azvyae/sapa
```

On Fedora and Arch, use the name of the package you downloaded. The `.rpm` has no GPG signature, and `dnf` will tell you so.

## Update

Download the new version and install it with the same command. Your face, password and settings stay. To hear about new versions, use the *Watch* button on [GitHub](https://github.com/azvyae/sapa).

## Switch it off or remove it

Off for now:

```sh
sudo sapa off
```

Remove it from Ubuntu or Debian:

```sh
sudo apt purge sapa
```

Remove it from Fedora or Red Hat:

```sh
sudo dnf remove sapa
```

Remove it from Arch:

```sh
sudo pacman -R sapa
```

Your login settings go back to how they were. Your face data and the stored password are deleted too.

## If it does not work

Your password always works, so you cannot lock yourself out. Look at the log with this command, then [send a report](https://github.com/azvyae/sapa/issues/new?template=device.yml):

```sh
journalctl -u sapa -n 50
```

Fedora has a few causes of its own. They are in the guide to [face unlock on Fedora](/en/face-unlock-fedora).
