---
title: Face unlock on Fedora 44 and 45, with SELinux on
h1: Face unlock on Fedora
label: Face unlock on Fedora
description: Log in to Fedora with your face and leave SELinux enforcing. How to install it, how authselect fits in, and what to check when GDM ignores you.
next: ir-camera-linux howdy-alternatives sudo-fingerprint-face
---
Face unlock works on Fedora 44 and 45 with SELinux enforcing. You need an infrared camera, a tool that brings its own SELinux rules, and login settings changed through `authselect` so that updates do not undo them.

## Install Sapa on Fedora

Download the `.rpm` from the [release page](https://github.com/azvyae/sapa/releases/latest) and install it with `dnf`:

```sh
sudo dnf install ./sapa-*.x86_64.rpm
```

Open **Sapa** from the app menu. It searches for the camera, learns your face, tests it, and only then changes your login. The same file works on Red Hat Enterprise Linux 10, AlmaLinux 10 and Rocky Linux 10.

Two honest notes. `dnf` will say that the package has no GPG signature. You can check where it came from with `gh attestation verify sapa-*.x86_64.rpm --repo azvyae/sapa`. And we tested the login screen, consoles, `sudo`, app prompts and the keyring on Fedora without a real camera. If you try it on a laptop, [tell us how it went](https://github.com/azvyae/sapa/issues/new?template=device.yml).

## Why face unlock often fails on Fedora

### SELinux keeps the login screen away from cameras

GDM runs in a confined domain called `xdm_t`, and that domain may not open video devices. `sudo` works because your terminal is not confined, while the login screen quietly falls back to the password. This is the most common report from Howdy users on Fedora.

See whether that is your problem:

```sh
sudo ausearch -m avc -ts boot | grep xdm_t
```

Please do not switch SELinux off for this. Howdy has shipped its own rules since 3.0.2. Sapa takes another road: the login screen never touches the camera and only talks to a small service, so its rules allow that one connection.

### authselect overwrites your changes

Many guides tell you to add a line to `/etc/pam.d/system-auth`. On Fedora that file is a link to one that `authselect` writes. Your line disappears the next time it runs, and `authselect` does not warn you about it.

The lasting way is a profile of your own. Sapa makes one called `custom/sapa`, based on the profile you have, and goes back to the old one when you switch it off. To see what is active:

```sh
authselect current
```

### Face and fingerprint together

Workstation can use a fingerprint reader through the feature `with-fingerprint`. Order matters here. If the reader comes first, `sudo` waits for a finger before anything looks at your face. Sapa puts the face first, then the finger, then the password.

## If your company requires a smart card

Features such as `with-smartcard-required` and `with-pam-u2f-2fa` say that everyone must show a card or a key. A face must not replace that, so Sapa stays off while one of them is on.

## Remove it again

```sh
sudo dnf remove sapa
```

This brings back your old login profile, removes the SELinux rules and deletes your face data.

## Questions

### Does it work on Silverblue or Kinoite?

We have not tried it there.

### And with KDE Plasma?

The Plasma login manager and SDDM are recognised as login screens. They use the same login settings as GDM, but we tested the real screen only with GDM on Fedora 45.

## Sources

- [authselect](https://github.com/authselect/authselect), and its manual page `authselect(8)`
- [Camera access is denied on the lock screen](https://github.com/boltgolt/howdy/issues/987), Howdy issue 987
- [Howdy 3.0.2 release notes](https://github.com/boltgolt/howdy/releases/tag/v3.0.2)
