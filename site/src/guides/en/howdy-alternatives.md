---
title: Howdy alternatives for Linux face unlock, compared (2026)
h1: Howdy alternatives for face unlock on Linux
label: Howdy alternatives
description: Howdy 3, Biopass and Sapa side by side: systems, infrared light, keyring, app prompts and security. Written by the maker of one, with its weak spots.
next: howdy-ubuntu windows-hello-on-linux linux-enable-ir-emitter
---
If you want face unlock on Linux in 2026, the realistic choices are Howdy 3, Biopass and Sapa. Howdy covers the most systems, Biopass adds fingerprints, and Sapa needs the least setup on a laptop with a Windows Hello camera.

I make Sapa, so read this with that in mind. Everything about the others comes from their own pages, as they were on 27 December 2026.

## Side by side

| | Howdy 3.0.2 | Biopass 2 | Sapa 1.2 |
| --- | --- | --- | --- |
| Systems | Ubuntu, Debian, Arch, Fedora, openSUSE | Debian, Ubuntu, Fedora, Arch | Ubuntu 24.04+, Debian 13+, Fedora 44+, RHEL 10, Arch |
| ARM | Yes | Yes | No |
| Fingerprint | No | Yes | No, but works beside the system's own |
| Setup app | Yes, `howdy-gtk` | Yes | Yes |
| Infrared lamp | Separate tool, linux-enable-ir-emitter | Built on the same tool | Built in |
| Opens the keyring | Not yet | Yes, through the TPM | Yes, through the TPM |
| Normal webcam | Yes | Yes | No |
| In use since | 2018 | 2024 | December 2026 |

## When Howdy is the better choice

Pick Howdy if you use openSUSE or an older system, have an ARM laptop, or want something thousands of people have used for years. After a long quiet stretch it got a big update: version 3.0 came out in November 2026 with a graphical app, a rewritten login module, SELinux rules and fixes for newer Python versions.

It also gives you more to tune. You can choose the camera, set a rotation for sideways sensors and change how strict it is.

Two things to know. The infrared lamp is not part of Howdy, so many laptops also need [linux-enable-ir-emitter](/en/linux-enable-ir-emitter). And the keyring stays locked after a face login, which [people keep asking about](https://github.com/boltgolt/howdy/issues/1092).

## When Biopass is the better choice

Pick Biopass if you want face and fingerprint from the same app, or a check against photos that also works on a normal webcam. It can open the GNOME keyring and KWallet after a face login. Its install command downloads a script and runs it as you, so have a look at that script first, as you should with any of them.

## When Sapa is the better choice

Pick Sapa if you have a Windows Hello laptop and want it to work without editing files.

- It finds the infrared camera and switches the lamp on by itself, for every single scan.
- It works in app prompts. Newer systems run those in a sandbox without camera access, so Sapa leaves the camera to a small system service.
- It checks who is asking. A face never counts for an SSH login, for another account or for `su`.

Its weak spots are just as real. It is new. It has been tested with a camera on one laptop, a Lenovo Yoga Pro 7, and [fifteen more devices](/en/laptops) are only expected to work because their owners reported the same setting through another tool. Nobody has tried printed photos or masks against it yet. It does nothing for ARM laptops or normal webcams.

## Questions people ask

### Can I install two of them?

Please do not. They fight over the camera, and only one can use it at a time. Remove the first one before you try the second. The packages of Sapa and Howdy cannot be installed together.

### Is Howdy dead?

No. Its last stable version was from 2020 for a long time, which is why older posts say so. Version 3.0.1 and 3.0.2 were both released in November 2026.

### Which one is the most secure?

None has an independent certification. All three say that a face is weaker than a password. The guide on [how safe face unlock is](/en/is-face-unlock-safe) explains what to look for.

## Sources

- [Howdy releases](https://github.com/boltgolt/howdy/releases) and [its security note](https://github.com/boltgolt/howdy#a-note-on-security)
- [Biopass readme](https://github.com/TickLabVN/biopass)
- [Sapa security notes](https://github.com/azvyae/sapa#security-honestly)
