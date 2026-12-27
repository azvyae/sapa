# Sapa

Face unlock for Linux laptops with a Windows Hello infrared camera. One `.deb`, set up in an app.

*Sapa* is Indonesian for "greet".

![The setup app: start page, learning a face, and settings](docs/app.png)

- **Everywhere you type your password:** first login after boot, lock screen, `sudo`, `su`, installing apps and snaps, system settings.
- **Opens your keyring:** Chrome and other apps do not ask for a password after a face login.
- **Survives reboots and suspend:** the infrared light is switched on again for every single scan, and checked in the picture.
- **Works in the dark**, and offline. Nothing leaves the laptop, no pictures are saved.
- **Your password always works.** If the camera or Sapa fails, the normal prompt appears.

## Install

You need Ubuntu 24.04 or newer, or Debian 13 or newer, on a 64-bit Intel or AMD laptop.

1. Download `sapa_*_amd64.deb` from the [latest release](https://github.com/azvyae/sapa/releases/latest).
2. Double-click it, or run `sudo apt install ./sapa_*_amd64.deb`.
3. Open **Sapa** from the app menu and follow the steps. It takes about a minute.

Installing alone changes nothing about your login. Face unlock starts when you turn it on in the app.

At the first login after boot, choose your name and look at the camera.

## Does my laptop work?

If its camera is made for Windows Hello and connected over USB, probably. See [supported devices](docs/SUPPORTED_DEVICES.md) for what was tested and what others reported. To check yours without changing anything:

```sh
sapa report
```

## Why another one?

Howdy with linux-enable-ir-emitter often works at first and stops after a reboot. These are the causes, and what Sapa does about them:

| Problem | What happens | Sapa |
| --- | --- | --- |
| Cameras forget the light setting | Many reset it when the camera closes, so setting it once at boot is not enough | Sets it for every scan, looks at the frames, and tries again if they stay dark |
| Camera numbers move | `/dev/video2` can be another camera after a reboot. `/dev/v4l/by-id` gives the colour and infrared halves the same name | Recognises the camera by USB ID, interface and format. Never falls back to a different one |
| App prompts are sandboxed | New polkit versions hide cameras from login modules, so app installs fail | The login module only asks a small system service, which owns the camera |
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

The camera lights every other frame. Sapa looks for a face in the lit frames and compares them with the dark ones: a face on a phone or monitor does not reflect the infrared light and is refused.

It runs as a system service, so it is ready before anyone logs in. No kernel module is needed and Secure Boot stays on.

## Security, honestly

Face unlock is for convenience. Please read this before you rely on it:

- **It is weaker than a good password.** Screens are refused, but a printed photo that reflects infrared, or a mask, has not been tested and may get through. Someone who looks very much like you may too.
- **`sudo` with your face means any program you run can ask for `sudo` while you sit there.** Turn "Terminal" off in the app if that worries you.
- **The stored password** is encrypted with your TPM chip and a key on the disk, and given only to login screens. But anyone who becomes administrator on your laptop can read it. If your disk is not encrypted, that includes someone who steals the laptop and boots it from a USB stick. Use disk encryption, or skip this step in the app and type the keyring password yourself.
- After 5 wrong faces in a row, only the password works until you use it once.
- Remote logins over SSH never use the camera, and neither does a laptop with a closed lid.

Matching uses the open YuNet and SFace models. At the default setting, about 1 in a million comparisons between different people passed, measured on 87 million pairs from the public LFW photos in one colour channel. Infrared pictures may behave differently.

## Terminal

```sh
sapa status          # what is set up
sudo sapa scan       # find the camera and its light
sudo sapa add        # learn your face
sudo sapa password   # let the keyring open too
sudo sapa test       # try it
sudo sapa on         # or: off
journalctl -u sapa   # what happened
```

## Remove

```sh
sudo apt purge sapa
```

This restores the login settings and deletes your face data and stored password.

## Build

```sh
sudo apt install libpam0g-dev
scripts/fetch-models.sh
cargo build --release
scripts/build-deb.sh
```

Tests: `cargo test`, `tests/package.sh` (login behaviour in a container), `tests/app.py` (the app), and `cargo test --test hardware -- --ignored --nocapture` with a real camera.

## Licence

MIT. The bundled models are YuNet (MIT) and SFace (Apache 2.0) from the [OpenCV model zoo](https://github.com/opencv/opencv_zoo).
