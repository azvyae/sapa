---
title: linux-enable-ir-emitter: when the IR light stays off
h1: When the infrared light stays off on Linux
label: IR light stays off
description: Why the infrared emitter stays dark or stops after a reboot on Linux, how to set up linux-enable-ir-emitter 7, and how to avoid harming the camera.
next: ir-camera-linux howdy-ubuntu windows-hello-on-linux
---
The infrared light stays off because most cameras wait for a command that only Windows sends. `linux-enable-ir-emitter` finds and sends that command. If it worked once and stopped after a reboot, you probably have version 6, and version 7 from November 2026 fixes the usual cause.

## Why it stops after a restart

There are two separate reasons.

**The camera resets the light.** Many of them drop the setting as soon as the last program closes the camera. Sending the command once at startup is then useless, because it is gone before you reach the login screen. The command has to come right before each scan.

This is what it looks like on a Lenovo Yoga Pro 7 when the light is set again each time:

<!-- frames -->

**The device got another number.** `/dev/video2` can become `/dev/video4`. Version 6 saved a path that both halves of the camera could share. Version 7 remembers the USB ID, serial number and interface.

## Set up version 7

Download the archive for your processor from the [releases](https://github.com/EmixamPP/linux-enable-ir-emitter/releases), then:

```sh
sudo tar -C /usr/local/bin/ --no-same-owner -m -vxzf linux-enable-ir-emitter*.tar.gz
linux-enable-ir-emitter configure
```

Choose *IR Enabler* and sit in front of the laptop. If it finds nothing, run it again with manual validation, so that you decide whether the light is on.

Do you use Howdy? This puts the command in front of every face check and also lets app prompts reach the camera:

```sh
sudo linux-enable-ir-emitter setup-howdy
```

Coming from version 6, run `linux-enable-ir-emitter migrate` first and then uninstall the old one. Version 7 no longer uses a service at startup.

## Can this damage my camera?

It can, though that is rare. The tool works by trying values on controls whose meaning it does not know. One owner reported that [their webcam stopped working](https://github.com/EmixamPP/linux-enable-ir-emitter/issues/190) on Windows as well, because its firmware had been overwritten.

You can lower the risk. Look at the [list of laptops](/en/laptops) first. If yours is on it, the documented Windows Hello control was enough there, and nothing had to be guessed.

## The documented way

Microsoft describes a control called *face authentication* for Windows Hello cameras, and the camera itself says which modes it has. Sapa writes only that control, with values that the camera lists. It does so before every scan and checks in the picture that the light really came on. If a camera needs some secret command instead, Sapa gives up rather than guess.

That makes linux-enable-ir-emitter the better tool for odd cameras, and Sapa the calmer one for ordinary Windows Hello laptops.

## Still dark?

- **It flashes once and goes out.** Known from the HP Envy x360 15-fh0 and Asus Zenbook S 16 ([issue 195](https://github.com/EmixamPP/linux-enable-ir-emitter/issues/195)).
- **The control is there and does nothing.** Reported for the Dell 14 Plus DB14250.
- **The colour camera has to run too.** Some Lenovo IdeaPad Pro 5 models light up only while the normal camera is on. Sapa tries that by itself.
- **It is not a USB camera.** Then neither tool can help. [This guide](/en/ir-camera-linux) shows how to tell.

## Sources

- [linux-enable-ir-emitter 7.0.0 release notes](https://github.com/EmixamPP/linux-enable-ir-emitter/releases/tag/7.0.0)
- [UVC extensions for Windows cameras](https://learn.microsoft.com/windows-hardware/drivers/stream/uvc-extensions-1-5), Microsoft
- [Supported devices of Sapa](https://github.com/azvyae/sapa/blob/main/docs/SUPPORTED_DEVICES.md), with a link to each report
