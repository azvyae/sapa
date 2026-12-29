# Sapa

Face unlock for Linux laptops with a Windows Hello infrared camera. One package, set up in an app.

**[sapa.azvya.dev](https://sapa.azvya.dev)** · [Install](https://sapa.azvya.dev/en/install) · [Guides](https://sapa.azvya.dev/en/guides) · [Report your laptop](https://github.com/azvyae/sapa/issues/new?template=device.yml) · [Changelog](CHANGELOG.md)

*Sapa* is Indonesian for "greet".

![The setup app: start page, learning a face, and settings](docs/app.png)

- **Everywhere you type your password:** first login after boot, lock screen, `sudo`, installing apps and snaps, system settings.
- **Opens your keyring:** Chrome and other apps do not ask for a password after a face login.
- **Survives reboots and suspend:** the infrared light is switched on again for every single scan, and checked in the picture.
- **Works in the dark**, and offline. Nothing leaves the laptop, no pictures are saved.
- **Asks before a program uses your face.** An AI agent or a script that wants `sudo` opens a window first.
- **Your password always works.** If the camera or Sapa fails, the normal prompt appears.

## Install

You need a 64-bit Intel or AMD laptop with one of these:

| System | File in the [latest release](https://github.com/azvyae/sapa/releases/latest) | Install it |
| --- | --- | --- |
| Ubuntu 24.04 or newer, Debian 13 or newer | `sapa_*_amd64.deb` | Double-click it, or `sudo apt install ./sapa_*_amd64.deb` |
| Fedora 44 or newer, Red Hat Enterprise Linux 10, AlmaLinux 10, Rocky Linux 10 | `sapa-*.x86_64.rpm` | `sudo dnf install ./sapa-*.x86_64.rpm` |
| Arch Linux | `sapa-*-x86_64.pkg.tar.zst` | `sudo pacman -U sapa-*-x86_64.pkg.tar.zst` |

Then open **Sapa** from the app menu and follow the steps. It takes about a minute.

On Fedora, Red Hat and Arch, everything except a real camera has been tested, on Fedora 44, Fedora 45, AlmaLinux 10 and Arch. Please [tell how it went](https://github.com/azvyae/sapa/issues/new?template=device.yml).

Installing alone changes nothing about your login. Face unlock starts when you turn it on in the app.

At the first login after boot, choose your name and look at the camera.

## Does my laptop work?

If its camera is made for Windows Hello and connected over USB, probably. See [supported devices](docs/SUPPORTED_DEVICES.md) for what was tested and what others reported. To check yours without changing anything:

```sh
sapa report
```

Then please [tell others how it went](https://github.com/azvyae/sapa/issues/new?template=device.yml). Laptops that work join the list.

## Why another one?

Sapa was made because Howdy 2 with linux-enable-ir-emitter 6 often worked at first and stopped after a reboot. Both got large updates in November 2026 that fix a good part of this, and [this comparison](https://sapa.azvya.dev/en/howdy-alternatives) says when they are the better choice. These are the causes, and what Sapa does about them:

| Problem | What happens | Sapa |
| --- | --- | --- |
| Cameras forget the light setting | Many reset it when the camera closes, so setting it once at boot is not enough | Sets it for every scan, looks at the frames, and tries again if they stay dark |
| Camera numbers move | `/dev/video2` can be another camera after a reboot. `/dev/v4l/by-id` gives the colour and infrared halves the same name | Recognises the camera by USB ID and by its place inside the laptop. Never switches to a different one |
| App prompts are sandboxed | New polkit versions hide cameras from login modules, so app installs fail unless that is opened up | The login module only asks a small system service, which owns the camera |
| Guessing can break cameras | Trying random vendor commands [has erased camera firmware](https://github.com/EmixamPP/linux-enable-ir-emitter/issues/190) | Writes only [Microsoft's documented control](https://learn.microsoft.com/windows-hardware/drivers/stream/uvc-extensions-1-5), with values the camera lists itself |

## How it works

```mermaid
flowchart LR
    A[Login screen, sudo, app prompt] --> B[pam_sapa.so]
    B -->|local socket| C[Sapa service]
    C --> D[Switch infrared light on]
    D --> E[Compare face in lit frames]
    E -->|match| F[Unlock]
    E -->|no match| G[Password prompt]
    C -.->|login screens only| H[Password from TPM opens the keyring]
    H --> F
```

The camera lights every other frame. Sapa looks for a face in the lit frames and compares them with the dark ones, because a face on a phone or monitor does not reflect the infrared light.

It runs as a system service, so it is ready before anyone logs in. No kernel module is needed and Secure Boot stays on.

## AI agents and scripts

What you ask for yourself is checked right away: `sudo` typed in a terminal, or a click in an app. When a program asks on its own, a window shows who it is and what it wants to run. Slide the face into the frame, and Sapa checks yours.

This works with Claude Code, Codex, T3 Code and everything else that can run `sudo -n`, so an agent never needs your password. Tell it how with a few lines in your `AGENTS.md` or `CLAUDE.md`:

```sh
sapa agents >> ~/AGENTS.md
```

An agent can say why it asks: `SAPA_REASON="Install the missing library" sudo -n apt install libfoo`.

For this, Sapa adds `Defaults noninteractive_auth` in `/etc/sudoers.d/sapa`. It lets nobody in by itself. It only makes `sudo -n` ask Sapa before it gives up. The switch "AI agents and scripts" in the app removes it.

```mermaid
flowchart LR
    A[sudo or app prompt] --> B{Real key press or click right before it, in the same place?}
    B -->|yes| F[Face check]
    B -->|no| W[Window: who, what, why]
    W -->|slider moved by hand| F
    W -->|declined, or a minute without an answer| P[Password]
    F -->|match| Y[Administrator rights]
```

## Security, honestly

Face unlock is for convenience. Please read this before you rely on it:

- **It is weaker than a good password.** Sapa is built to refuse faces on screens, printed photos and masks have no special defence, and none of these have been tried for real yet. Someone who looks very much like you may get in too. A camera whose light does not blink cannot tell screens apart at all; the app says so.
- **Programs are asked about, but a harmful one can still trick you.** It cannot press the slider itself. It can wait until you use `sudo` and act then, or replace the `sudo` command in your terminal, as with any password. Read the command in the window before you slide. If you want none of this, turn "AI agents and scripts" off, or "Administrator rights" altogether.
- **Other accounts, SSH logins and system services never get a face check.** While someone is logged in to your account remotely, or a program from such a login still runs, your face gives no administrator rights at all.
- **Sapa listens for key presses** to know whether you asked. The kernel passes on Enter, the right arrow, clicks and touches and drops the rest, so Sapa never learns what you type. With a key remapper such as keyd, every request counts as one of a program, and the slider may not accept your mouse or keyboard either.
- **The stored password** is encrypted with your TPM chip and a key on the disk. It is handed out only at the first login, to open the keyring. An administrator can read it, and so can a harmful program that already runs as you and waits for that login. If your disk is not encrypted, someone who steals the laptop and boots it from a USB stick can get it too. Use disk encryption, or skip this step in the app and type the keyring password yourself.
- **A camera you plug in can be swapped for a fake one.** The built-in camera cannot, because Sapa accepts it only in its place inside the laptop.
- After 5 wrong faces in a row, only the password works until you use it once. Restarting does not reset this.
- With the lid closed, the built-in camera is not used.

Matching uses the open YuNet and SFace models. At the default setting, about 1 in a million comparisons between different people passed, measured on 87 million pairs from the public LFW photos in one colour channel. Infrared pictures may behave differently.

## Terminal

```sh
sapa status          # what is set up
sudo sapa scan       # find the camera and its light (--external: also cameras you plugged in)
sudo sapa add        # learn your face
sudo sapa password   # let the keyring open too
sudo sapa test       # try it
sudo sapa on         # or: off
sapa agents          # what to tell an AI agent
journalctl -u sapa   # what happened
```

## Check a download

Every release from 1.0.0 on carries proof that GitHub built it from this repository:

```sh
gh attestation verify sapa_*_amd64.deb --repo azvyae/sapa    # or the .rpm or .pkg.tar.zst
```

The `.rpm` has no GPG signature, and `dnf` says so while installing it.

Found a security problem? Please [report it privately](https://github.com/azvyae/sapa/security/advisories/new).

## Remove

```sh
sudo apt purge sapa     # Ubuntu, Debian
sudo dnf remove sapa    # Fedora, Red Hat
sudo pacman -R sapa     # Arch
```

This restores the login settings and deletes your face data and stored password.

## Build

```sh
sudo apt install libpam0g-dev
scripts/fetch-models.sh
cargo build --release
scripts/build-deb.sh    # or build-rpm.sh (needs rpmbuild), build-arch.sh (needs makepkg)
```

Tests: `cargo test`, `tests/package.sh` (login behaviour in a container), `tests/selinux.sh` (a Fedora virtual machine), `tests/app.py` and `tests/window.py` (the app and the asking window), `bun test` in `site/` (the website), and `cargo test --test hardware -- --ignored --nocapture` with a real camera.

## Licence

MIT. The bundled models are YuNet (MIT) and SFace (Apache 2.0) from the [OpenCV model zoo](https://github.com/opencv/opencv_zoo).
