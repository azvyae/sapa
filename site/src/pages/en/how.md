## One scan from start to finish

1. The login screen, `sudo` or an admin prompt asks Sapa's login module. This module is small and never touches the camera.
2. It passes the question to the Sapa service over a local socket, together with who is asking.
3. The service checks that this person is sitting at the laptop. SSH logins, other accounts and system services are refused here, before the camera comes on.
4. The camera opens and its infrared light is set again. Sapa looks at the picture to see whether the light really came on.
5. It looks for a face in the lit frames and compares them with the dark ones beside them. A phone or monitor does not get brighter, so it is refused.
6. Two frames in a row have to match the face you enrolled. Only then is the answer yes.

If any step fails, the usual password field appears. The whole scan ends by itself after five seconds.

## Why a service holds the camera

Recent versions of Ubuntu, Debian, Fedora and Arch run admin prompts in a closed room that cannot see cameras. A login module that opens the camera itself fails there. On Fedora and Red Hat, SELinux also keeps the login screen away from cameras.

Sapa leaves the camera to a single system service. That program may use the camera and the TPM chip, and has no access to the internet or to your home folder.

## Opening the keyring

A face login produces no password, but the keyring needs one. If you allow it, Sapa keeps your login password locked with the TPM chip and a key on the disk. It is used once, at the first login after starting the laptop. While you stay logged in, the service will not hand it out again.

When your password changes, Sapa learns the new one as soon as you log in with it. For other ways to deal with this, read [login keyring did not get unlocked](/en/login-keyring-not-unlocked).

## How the login settings are changed

- **Ubuntu and Debian** use their own tool, `pam-auth-update`.
- **Fedora and Red Hat** use `authselect`. Sapa makes a profile based on yours and brings the old one back when you switch it off.
- **Arch** has no such tool. Sapa adds three lines to `/etc/pam.d/system-auth` and takes them out again when you switch it off, so the file is exactly what it was.

Files you have edited by hand are not overwritten. You can read the code on [GitHub](https://github.com/azvyae/sapa).
