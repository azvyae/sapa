---
title: Fix "The login keyring did not get unlocked" on Linux
h1: The login keyring did not get unlocked
label: Login keyring not unlocked
description: Why Ubuntu, Fedora and Mint say the login keyring did not get unlocked after auto-login, fingerprint, face or a new password, and how to fix each case.
next: chrome-keyring-password sudo-fingerprint-face howdy-alternatives
---
"The login keyring did not get unlocked when you logged into your computer" means that you got into the desktop without typing the password your keyring is locked with. Which fix is right depends on how you logged in.

## Find your case

| How you logged in | What went wrong | Fix |
| --- | --- | --- |
| Automatic login | Nobody typed a password | Switch auto-login off, or accept an open keyring |
| Fingerprint or face | A yes from the sensor is not a password | Type it once per start, or use a tool that keeps it in the TPM |
| Normal password | The keyring still has an older password | Change the keyring password to match |

## Case 1: you changed your password

If you change your password yourself in Settings or with `passwd`, the keyring follows along. If an administrator or `sudo passwd yourname` changed it, the keyring keeps the old one, because nobody knew the old password at that moment.

1. Install and open **Passwords and Keys**: `sudo apt install seahorse`, or `sudo dnf install seahorse` on Fedora.
2. Right-click **Login** and choose **Change Password**.
3. Enter the old password, then your current login password twice.

You do not remember the old one? Then the content is lost, as it is encrypted. Move the file away and log in again to get a fresh keyring:

```sh
mv ~/.local/share/keyrings/login.keyring ~/login.keyring.old
```

Apps will ask you to sign in again after that.

## Case 2: automatic login

You have two honest choices.

- **Switch automatic login off** in Settings, System, Users. The first password then opens everything.
- **Give the keyring an empty password** with the steps above. The message is gone, but every saved password is on your disk without encryption. Do this only if the whole disk is encrypted.

## Case 3: fingerprint or face

A fingerprint reader answers yes or no. It never knows your password, so there is nothing to open the keyring with. That is why the window shows up when Chrome starts, even though you are logged in already.

The easy way out is to use the password for the first login after starting the computer and your finger or face for everything afterwards. The keyring stays open until you log out.

The comfortable way is to have the password stored so that only your computer can read it. Tools do this with the TPM chip:

- Sapa stores it if you ask it to, encrypted with the TPM and a key on the disk, and hands it out only at the first login. It works for your face, not for a fingerprint reader.
- Biopass offers the same for face and fingerprint.
- Howdy cannot do it [yet](https://github.com/boltgolt/howdy/issues/1092).

Know the price. The password now exists on the disk in a form that your computer can open, so an administrator can read it as well. Without disk encryption, a thief who starts your laptop from a USB stick could get at it too. The [safety page](/en/safety) has the details.

## What not to do

Do not delete everything in `~/.local/share/keyrings`. That folder also holds other keyrings, and an old copy is your only way back if you remember the password later. Move files instead of deleting them.

## Questions

### Is it a virus or a hack?

No. The message comes from GNOME Keyring, the part of your desktop that stores passwords.

### Why does it come up when I open Chrome?

Chrome is often the first app that needs a saved password. More on that in [Chrome keeps asking for a keyring password](/en/chrome-keyring-password).

## Sources

- [GNOME Keyring and PAM](https://wiki.gnome.org/Projects/GnomeKeyring/Pam), GNOME wiki archive
- [GNOME Keyring on the Arch wiki](https://wiki.archlinux.org/title/GNOME/Keyring), including fingerprint logins
- [The question on Ask Ubuntu](https://askubuntu.com/questions/918712/the-login-keyring-did-not-get-unlocked-when-you-logged-into-your-computer)
