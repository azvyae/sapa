# Changelog

## 1.2.0

**Now also for Arch Linux.** There is a `.pkg.tar.zst`, which should suit systems based on Arch as well, as long as they use its login files.

- Arch has no tool that manages login settings, so Sapa adds three lines to `/etc/pam.d/system-auth`. Turning face unlock off takes them out again and leaves the file exactly as it was.
- If that file is not the one Arch ships, or if it requires a second step such as a security key, Sapa leaves it alone and says so.
- Three wrong passwords lock an account on Arch. A face does not get around that lock.

No camera has been tried on Arch yet. Login, `sudo`, app prompts, keyring and updates were tested without one, so [reports](https://github.com/azvyae/sapa/issues/new?template=device.yml) are very welcome.

## 1.1.0

**Now also for Fedora and Red Hat.** There is an `.rpm` for Fedora 44 and 45, Red Hat Enterprise Linux 10 and its relatives such as AlmaLinux 10, beside the `.deb`.

- The login settings are changed through `authselect`, in a profile of its own that follows updates of the original. Turning face unlock off brings the old profile back. Files that were edited by hand are left alone.
- Where a smart card or a security key is required at every login, a face does not replace it.
- SELinux stays on. The package brings rules that let login screens, text consoles and app prompts reach the Sapa service, and nothing else.
- The Plasma login manager is recognised as a login screen.

No camera has been tried on Fedora or Red Hat yet. Login screen, console, `sudo`, app prompts, keyring and SELinux were tested without one, so [reports](https://github.com/azvyae/sapa/issues/new?template=device.yml) are very welcome.

## 1.0.0

**Update if you use 0.1.0.** Two independent security audits of 0.1.0 found that a face check could be used by someone other than the person in front of the camera. A third one checked the fixes, and what it found is fixed as well.

Security:

- **Only the person at the laptop can use their face.** In 0.1.0, another account could become you with `su` or get administrator rights through `pkexec` while you sat there, and an SSH login could do the same. Sapa now learns who asked, and refuses other accounts, system services and remote logins. While a remote login to your account is open, or a program from it still runs, your face gives no administrator rights at all. `su` never uses a face.
- **The stored password leaves the vault only at the first login.** Before, programs running as you could wait for it at every screen unlock.
- **The built-in camera cannot be replaced by a copy.** It is now tied to its place inside the laptop, which a USB gadget cannot fake.
- **Only the face in front counts**, not an owner somewhere in the background.
- **One switch for administrator rights.** `sudo` and app dialogs give the same rights, so turning off just one protected nothing. If either was off in 0.1.0, the new switch is off.
- Changing the camera or the switches needs an administrator's account. Approving someone's own face no longer hands them these.
- Settings and face data are created with fixed permissions and refused if others could have written them.
- Failed attempts are counted across restarts.
- Searching for the camera in bright sun no longer saves a setting that skips the check against screens. Such settings from 0.1.0 are corrected for cameras with a blinking light. If the app says that your camera cannot tell a face on a screen from a real one, search for the camera again in a dark room.
- If Sapa cannot read who is logged in or how many attempts failed, it asks for the password.
- Releases are built without shared caches from pinned actions, and carry a [build attestation](https://docs.github.com/actions/security-for-github-actions/using-artifact-attestations).

Fixed: face checks could hang for nine seconds on Ubuntu 24.04 and Debian 13.

Also new: the website [sapa.azvya.dev](https://sapa.azvya.dev) and a form for device reports.

Updating keeps your face, password and settings. If the camera cannot be found during the update, open Sapa and search for it once more.

## 0.1.0

First release.
