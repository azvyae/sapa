---
title: Is face unlock on Linux safe? Howdy, Sapa and photos
h1: Is face unlock on Linux safe?
label: Is face unlock safe?
description: What a photo, a lookalike, a stolen laptop or a bad program can do against face unlock on Linux, and five settings that matter more than the tool.
pair: apakah-face-unlock-aman
next: howdy-alternatives login-keyring-not-unlocked sudo-fingerprint-face
---
Face unlock on Linux is safe enough against someone who grabs your laptop in a café, and weaker than a good password against someone who prepares for you. The makers of Howdy say so in their own readme, and the same goes for Sapa.

## Against a photo

This depends on the camera more than on the software.

- **Normal webcam:** a good photo can be enough. Howdy warns about exactly this.
- **Infrared camera:** a phone or monitor stays dark in infrared, so a face on a screen has nothing to show. Printed paper is harder to rule out, because paper reflects infrared light.
- **Infrared camera with a blinking light:** the software can compare lit and unlit frames. A real face gets brighter with each blink. Sapa does this and refuses a face that does not follow the light.

Nobody has tested printed photos, screens or masks against Sapa in real life yet, so we do not claim that they fail.

## Against someone who looks like you

Every system lets a few strangers in. Microsoft demands fewer than 1 in 100,000 for Windows Hello. At its standard setting, Sapa accepted about 1 in a million comparisons between different people, measured on 87 million pairs of public photos.

Do not read too much into that number. Those were ordinary photos rather than infrared pictures, and brothers, sisters and twins are a different matter from random strangers.

## Against programs on your own computer

This is the one most people miss. You sit in front of the laptop all day, so your face says yes whenever something asks. A harmful program can start `sudo` and your face approves it before you have read a word.

Sapa checks your face right away only when you typed the command or clicked yourself. For a program it opens a window with the command, and you move a slider first. You can also turn off face unlock for admin rights and keep it for the lock screen.

## Against a thief

A locked screen does not protect the disk. Whoever has your laptop can take the drive out or start from a USB stick and read everything, however you log in. Only disk encryption stops that, so check whether yours is on:

```sh
lsblk -o NAME,TYPE,MOUNTPOINT | grep crypt
```

No output means no encryption.

## What to look for in a tool

| Question | Why it matters |
| --- | --- |
| Does it need an infrared camera? | Without one, a photo may do |
| Does it lock after some wrong faces? | Otherwise anyone can keep trying |
| Does it know who is asking? | An SSH session should not borrow the face at the desk |
| Does it save pictures of you? | Those make the best photo to fool it with |
| What does the password fall back to? | It has to work when the camera breaks |

Sapa needs infrared, accepts only the password after five wrong faces, refuses SSH and other accounts, and stores numbers instead of pictures. We had it checked in several security reviews before version 1.0, and those [found real holes in 0.1](https://github.com/azvyae/sapa/blob/main/CHANGELOG.md). They are fixed, but it tells you how easy this is to get wrong.

## Five settings that matter more

1. Encrypt the disk.
2. Use a long password. It is still the main key, so nobody should be able to guess it.
3. Turn off faces for admin rights if you install a lot of unknown software.
4. Keep the lock time short.
5. If someone may force you to look at the camera, switch face unlock off before you travel.

## Sources

- [A note on security](https://github.com/boltgolt/howdy#a-note-on-security), Howdy
- [Windows Hello biometric requirements](https://learn.microsoft.com/en-us/windows-hardware/design/device-experiences/windows-hello-biometric-requirements), Microsoft
- [Security, honestly](https://github.com/azvyae/sapa#security-honestly), Sapa
