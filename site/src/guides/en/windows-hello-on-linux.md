---
title: Windows Hello on Linux: what works and what does not
h1: Windows Hello on Linux
label: Windows Hello on Linux
description: Windows Hello does not run on Linux, but its infrared camera can. See which face unlock tools exist, what your laptop needs, and where the limits are.
pair: windows-hello-di-linux
next: ir-camera-linux howdy-alternatives is-face-unlock-safe
---
Windows Hello itself does not exist for Linux. The infrared camera behind it does work, and tools such as Howdy, Biopass and Sapa use it to log you in, open the lock screen and answer `sudo` with your face.

People have asked for this on [Ask Ubuntu since 2017](https://askubuntu.com/questions/889363/is-there-an-alternative-to-windows-hello-for-linux). The answer has changed a lot since then, so here is where things stand in December 2026.

## What your laptop needs

Look for three things before you install anything.

- **An infrared camera.** A normal webcam sees a photo of you and the real you in much the same way. Windows Hello laptops have a second sensor that sees infrared light, plus a small infrared lamp.
- **A USB connection inside the laptop.** Most of these cameras are ordinary USB devices, even though they are built in. Microsoft Surface devices and some thin laptops with newer Intel chips use another connection called MIPI, and the common tools cannot reach those.
- **A lamp that Linux can switch on.** Many cameras start with the lamp off. Windows turns it on through a control Microsoft documents, and a Linux tool has to do the same.

The guide on [checking for an infrared camera](/en/ir-camera-linux) shows how to find out in a few minutes.

## What works today

| Where | Works with a face? |
| --- | --- |
| Login screen (GDM, SDDM, LightDM) | Yes |
| Lock screen | Yes |
| `sudo` in a terminal | Yes |
| App prompts for admin rights | Depends on the tool, because newer systems hide the camera from login modules |
| Keyring with saved passwords | Only when the tool stores your password safely, see below |
| Signing in to websites with a passkey | No, that part of Windows Hello has no counterpart here |
| Logging in over SSH | No, and it should not |

## The part people trip over: the keyring

Chrome, Wi-Fi and many other apps keep their passwords in a keyring, and that keyring is locked with your login password. Log in with a face and nobody typed that password, so a window asks for it a minute later.

Windows avoids this with a chip called the TPM. Linux can do it as well: the tool keeps your password sealed by the TPM and hands it to the keyring at login. Sapa does this if you want it to. Biopass has a similar option. Howdy [does not have it yet](https://github.com/boltgolt/howdy/issues/1092), though its author is open to it. If you already see the message, read [how to fix the login keyring](/en/login-keyring-not-unlocked).

## Which tool to pick

- **Howdy** is the best known one and runs on the most systems, including openSUSE and ARM laptops.
- **Biopass** handles face and fingerprint in one app.
- **Sapa** is ours. It is one file for Ubuntu, Debian, Fedora, Red Hat or Arch, switches the lamp on again for every scan, and works in app prompts without extra setup.

The [comparison of Howdy alternatives](/en/howdy-alternatives) goes through them with their weak spots, ours included.

## How safe is it?

Less safe than a good password. Microsoft requires that at most 0.001% of strangers get in with Windows Hello and that cameras resist photos. No Linux tool has been certified against that. Treat a face as a quick way in and keep your password strong. There is more in [is face unlock safe](/en/is-face-unlock-safe).

## Common questions

### Can I use my normal webcam?

Howdy lets you, but a printed photo may then be enough to log in. Sapa refuses to, and asks for an infrared camera.

### Does it need Secure Boot to be off?

No. None of the tools above installs a kernel module, so Secure Boot can stay on.

### Will Windows still work on the same laptop?

Yes, as long as the tool uses only the documented control. Tools that try out random camera commands have [broken cameras before](https://github.com/EmixamPP/linux-enable-ir-emitter/issues/190), for Windows too.

## Sources

- [Windows Hello biometric requirements](https://learn.microsoft.com/en-us/windows-hardware/design/device-experiences/windows-hello-biometric-requirements), Microsoft
- [UVC extensions for Windows cameras](https://learn.microsoft.com/windows-hardware/drivers/stream/uvc-extensions-1-5), Microsoft
- [Howdy](https://github.com/boltgolt/howdy) and [Biopass](https://github.com/TickLabVN/biopass) on GitHub, read in December 2026
