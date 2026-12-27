---
title: Does my laptop have an IR camera? How to check on Linux
h1: How to check for an infrared camera on Linux
label: Check for an IR camera
description: Find out in five minutes whether your laptop has a Windows Hello infrared camera, which /dev/video it is, and whether Linux can switch on its light.
pair: kamera-ir-laptop
next: linux-enable-ir-emitter windows-hello-on-linux howdy-alternatives
---
Run `v4l2-ctl --list-devices` and look for a second camera. If one of the devices offers only a grey format, your laptop has an infrared camera, and there is a good chance that face unlock will work.

## Step 1: list the cameras

```sh
sudo apt install v4l-utils     # Fedora: sudo dnf install v4l-utils
v4l2-ctl --list-devices
```

A Windows Hello laptop usually shows two cameras, sometimes with the same name, and each of them gets two device numbers:

```
Integrated Camera: Integrated C (usb-0000:00:14.0-6):
        /dev/video0
        /dev/video1
        /dev/video2
        /dev/video3
```

## Step 2: find the grey one

Ask each device for its formats:

```sh
v4l2-ctl -d /dev/video2 --list-formats-ext
```

- `MJPG` and `YUYV` in sizes like 1920x1080 belong to the normal colour camera.
- `GREY` in a small size, often 640x360 or 640x480, is the infrared camera.
- An empty list is a helper device without pictures. Skip it.

## Step 3: look through it

```sh
ffplay /dev/video2
```

Press `q` to stop. If the picture is dark and you can only just make yourself out, the camera works and its lamp is off. If it is bright, or flickers between bright and dark, the lamp is on. The flicker is intended. Windows compares lit and unlit frames to tell a face from a screen.

<!-- frames -->

You can often see the lamp as a faint red glow beside the lens. It is easiest to spot in a dark room.

## Step 4: check for the Windows Hello control

Cameras made for Windows Hello offer a standard control for that lamp. Sapa has a command that looks for it and changes nothing:

```sh
sapa report
```

A line with `Windows Hello control` means that the lamp can be switched on the documented way. Compare your model with the [list of laptops](/en/laptops) too.

## No infrared camera in the list?

- **Is it on MIPI?** Microsoft Surface devices and some thin laptops connect the camera without USB. This shows up as an IPU device. `v4l2-ctl --list-devices | grep -i ipu` finds it. Face unlock tools for USB cameras cannot use it.
- **Is it switched off?** Look for a privacy slider, a camera key and a camera setting in the BIOS.
- **Does Windows know about it?** In Windows, open Settings, Accounts, Sign-in options. If facial recognition says that no compatible camera was found, the laptop has none.

An external Windows Hello webcam is an option as well. The NexiGo HelloCam N930W is on our list as reported to work.

## Why the number changes

`/dev/video2` is handed out in the order cameras appear, so it can be another device after a restart or once you plug in a webcam. `/dev/v4l/by-id/` does not always help either, since both halves of a laptop camera can have the same name there. `/dev/v4l/by-path/` follows the port and stays the same.

## Sources

- [UVC extensions for Windows cameras](https://learn.microsoft.com/windows-hardware/drivers/stream/uvc-extensions-1-5), Microsoft
- [linux-enable-ir-emitter readme](https://github.com/EmixamPP/linux-enable-ir-emitter), on telling USB and IPU cameras apart
- [Howdy on the Arch wiki](https://wiki.archlinux.org/title/Howdy)
