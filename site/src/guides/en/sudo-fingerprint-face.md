---
title: Use your fingerprint or face for sudo on Ubuntu, Fedora
h1: Use your fingerprint or face for sudo
label: sudo by finger or face
description: Turn on fingerprint or face for sudo on Ubuntu, Debian and Fedora, get back to the password quickly, and learn when it is better to leave it off.
next: is-face-unlock-safe face-unlock-fedora login-keyring-not-unlocked
---
On Ubuntu and Debian, `sudo pam-auth-update` has a checkbox for fingerprints that also covers `sudo`. On Fedora it is `sudo authselect enable-feature with-fingerprint`. For your face you need an infrared camera and an extra tool.

## Fingerprint on Ubuntu and Debian

Add a finger first in Settings, System, Users, Fingerprint Login. Or in a terminal:

```sh
sudo apt install fprintd libpam-fprintd
fprintd-enroll
fprintd-verify
```

Then tick *Fingerprint authentication* here and confirm:

```sh
sudo pam-auth-update
```

Test it in a new terminal, and keep the old one open until you know it works:

```sh
sudo -k
sudo true
```

## Fingerprint on Fedora

```sh
sudo dnf install fprintd fprintd-pam
fprintd-enroll
sudo authselect enable-feature with-fingerprint
```

Do not edit `/etc/pam.d/system-auth` by hand. `authselect` writes that file and will drop your changes.

## Get to the password faster

A common complaint is that `sudo` waits for a finger while you want to type. Ubuntu's setting allows one try and gives up after ten seconds. Pressing `Ctrl+C` cancels the whole command rather than just the finger, so a short wait is what you want. You find the numbers in this file:

```sh
grep pam_fprintd /usr/share/pam-configs/fprintd
```

If the reader annoys you in the terminal but not on the lock screen, untick it in `pam-auth-update`. The GNOME login screen has its own fingerprint setting and keeps working.

## Your face instead

A face has one advantage over a finger here. Your hands stay on the keyboard. Sapa does this on laptops with a Windows Hello camera:

1. [Install it](/en/install) and open the app.
2. Let it learn your face.
3. Leave the switch for administrator rights on.

From then on `sudo` looks at you first and shows the password prompt if that fails. App prompts do the same. If a script or an AI agent runs `sudo`, a window asks you first. SSH sessions and other accounts always get the password prompt, because the person at the desk did not ask for anything.

## Should you?

`sudo` is the last question between a program and your whole system. A password makes you stop and think. A finger you still lift on purpose. A face is there all the time, so a tool that checks it without asking gives every program you start a yes. Sapa asks in a window when a program and not you wants admin rights.

That is fine for many people on a personal laptop. If you run scripts from the internet or work with other people's data, leave faces for the lock screen and type a password for `sudo`.

## And NOPASSWD?

You can also tell `sudo` to never ask, with a `NOPASSWD` rule. Then every program you run has admin rights, whether you sit there or not. If you need it for a single command, allow only that command:

```sh
echo "$USER ALL=(root) NOPASSWD: /usr/bin/systemctl restart nginx" | sudo tee /etc/sudoers.d/nginx
sudo visudo -c
```

The last line checks the files for mistakes, because a broken one can lock you out of `sudo`.

## Sources

- [Log in with a fingerprint](https://help.gnome.org/users/gnome-help/stable/session-fingerprint.html), GNOME Help
- [Supported fingerprint readers](https://fprint.freedesktop.org/supported-devices.html), fprint
- [sudoers manual](https://www.sudo.ws/docs/man/sudoers.man/)
