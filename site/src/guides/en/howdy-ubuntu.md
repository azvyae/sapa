---
title: Howdy on Ubuntu 26.04 and 24.04: install and fix it
h1: Howdy on Ubuntu 26.04 and 24.04
label: Howdy on Ubuntu
description: Install Howdy 3 on Ubuntu 24.04 or 26.04, and fix "command not found", externally-managed-environment, a dark camera and prompts that hang.
next: linux-enable-ir-emitter howdy-alternatives login-keyring-not-unlocked
---
Since November 2026 Howdy installs cleanly on Ubuntu 24.04 and 26.04 from its own PPA. Most guides you will find describe the old version 2.6.1, whose installer breaks on these releases, so check your version first.

## Install the current version

```sh
sudo add-apt-repository ppa:boltgolt/howdy
sudo apt update
sudo apt install howdy-gtk
howdy-gtk
```

The last command opens a setup window. The build can sit at 100% for more than a minute, which is normal. Then see what you got:

```sh
howdy version
```

You want 3.0.2 or newer. On 27 December 2026 the PPA had it for 22.04, 24.04 and 26.04, and 3.0.1 for 26.10.

## Fix: error externally-managed-environment

This comes from version 2.6.1. It tried to install Python packages system-wide, and Ubuntu has blocked that since 23.04. Remove it and install version 3:

```sh
sudo apt purge howdy
sudo apt update
sudo apt install howdy-gtk
```

Older posts tell you to add `--break-system-packages` or to patch files by hand. You no longer need that.

## Fix: howdy command not found

Also a leftover from a failed 2.6.1 installation, where the last steps never ran. The purge and install above solves it. If you made a link in `/usr/local/bin/howdy` following an old answer, delete it, because it hides the new command:

```sh
sudo rm /usr/local/bin/howdy
```

## Fix: the picture is dark or no face is found

Run this and look at the window:

```sh
sudo howdy test
```

- **You see a normal colour picture.** Howdy uses the wrong camera. Choose the infrared one with `sudo howdy config`. The guide on [infrared cameras](/en/ir-camera-linux) shows how to find it.
- **The picture is almost black.** The camera is right, but its lamp is off. That is the job of [linux-enable-ir-emitter](/en/linux-enable-ir-emitter).
- **It worked yesterday.** Camera numbers such as `/dev/video2` can change after a restart. Use a path from `/dev/v4l/by-path/` instead.

## Fix: app prompts hang or fail

Ubuntu 26.04 runs the window that asks for admin rights in a sandbox, and that sandbox cannot see cameras. `sudo` then works in a terminal while installing an app does not. Version 7 of linux-enable-ir-emitter has a command that opens the sandbox for the camera:

```sh
sudo linux-enable-ir-emitter setup-howdy
```

Reports of prompts that [still get stuck in GNOME 50 and 51](https://github.com/boltgolt/howdy/issues/1104) were open when this was written.

## Fix: the keyring asks for a password after login

That is expected with Howdy, on every Ubuntu version. A face unlocks the desktop, but not the keyring. You can turn Howdy off for the first login and keep it for the lock screen, or use a tool that opens the keyring. Your options are in [login keyring did not get unlocked](/en/login-keyring-not-unlocked).

## If you would rather start over

Sapa is another way to do the same thing on Ubuntu 24.04 and newer. It is one file, it switches the infrared lamp on itself and it works in app prompts. It is also much younger than Howdy and has been tried on far fewer laptops, so [check yours first](/en/laptops). Remove Howdy before you install it:

```sh
sudo apt purge howdy howdy-gtk
```

## Sources

- [Howdy installation instructions](https://github.com/boltgolt/howdy#installation) and [release notes](https://github.com/boltgolt/howdy/releases)
- [Howdy packages for Ubuntu](https://launchpad.net/~boltgolt/+archive/ubuntu/howdy), Launchpad
- Howdy issues [#890](https://github.com/boltgolt/howdy/issues/890), [#927](https://github.com/boltgolt/howdy/issues/927) and [#1104](https://github.com/boltgolt/howdy/issues/1104)
