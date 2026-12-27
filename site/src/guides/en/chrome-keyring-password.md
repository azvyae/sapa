---
title: Chrome keeps asking for a keyring password on Linux
h1: Chrome keeps asking for a keyring password
label: Chrome keyring password
description: Stop Chrome, Brave or VS Code from asking for a keyring password on Ubuntu and other Linux systems, without storing your passwords as plain text.
pair: keyring-ubuntu
next: login-keyring-not-unlocked sudo-fingerprint-face windows-hello-on-linux
---
Chrome asks because it keeps the key to your saved passwords in the system keyring, and that keyring is still locked. The right fix is to have the keyring open at login. The popular `--password-store=basic` trick makes the window go away by giving up the protection.

This goes for Brave, Edge, Chromium, VS Code, Slack and other apps built on the same base.

## Which window do you see?

### "Enter password to unlock your login keyring"

You logged in without typing your password, or the keyring has an older one. Enter your login password and the window stays away until the next start. To get rid of it for good, find your case in [the login keyring did not get unlocked](/en/login-keyring-not-unlocked).

### "Choose password for new keyring"

There is no keyring yet, so the system wants to make one. Use **your login password**, letter for letter, and call it *Login* if you are asked for a name. A keyring with the same password opens by itself when you log in.

### It asks for a "Default keyring"

A second keyring was made at some point with another password. Open **Passwords and Keys** (`seahorse`), right-click **Login** and choose **Set as default**. Enter the password for the other keyring one last time and tick *Automatically unlock this keyring whenever I'm logged in*.

## Why not just turn it off?

You will find this in many answers:

```sh
google-chrome --password-store=basic
```

It works. Chromium's own documentation calls this the *plain text* store. Your saved passwords and cookies are then readable for anyone who gets hold of the files, for example from a backup or a stolen laptop without disk encryption.

An empty keyring password has the same effect for every app at once. Both are acceptable on a computer with an encrypted disk that only you use. On a laptop you carry around, I would not do it.

## Did your passwords disappear?

Chrome encrypts saved passwords with the key in the keyring. If you delete the keyring or switch to another store, Chrome cannot read what it saved before. You may be signed out everywhere, and the password list looks empty.

Put things back the way they were before you save new ones: remove the option again, or move the old keyring file back. If you use Chrome Sync, signing in brings the passwords back too.

## When you log in with a face or finger

Then nobody types a password, and Chrome is usually the first app to notice. Type the password once after starting the computer, or use a tool that opens the keyring for you. Sapa can do that after a face login on Ubuntu, Debian, Fedora and Arch. [How it works](/en/how-it-works) explains where the password is kept meanwhile.

## Questions

### Does the message come from Google?

No, from GNOME Keyring on your computer. The password you enter does not go to Google.

### Does this happen on KDE?

There the store is called KWallet and the window looks different. The cause is the same: the wallet opens by itself only when its password is your login password.

## Sources

- [Linux password storage](https://chromium.googlesource.com/chromium/src/+/refs/heads/main/docs/linux/password_storage.md), Chromium documentation
- [GNOME Keyring on the Arch wiki](https://wiki.archlinux.org/title/GNOME/Keyring)
- [How to get rid of the Chrome keyring](https://askubuntu.com/questions/791950/how-to-get-rid-of-google-chrome-keyring), Ask Ubuntu
