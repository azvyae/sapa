## What is stored on your laptop

| What | Where | Who can read it |
| --- | --- | --- |
| Numbers describing your face, no photos | `/var/lib/sapa` | Administrators |
| Your login password, only if you allow it | `/var/lib/sapa`, locked with the TPM and a key on the disk | Administrators of that laptop |
| The chosen camera and the switches in the app | `/etc/sapa` | Every account |

Nothing is sent to the internet. The service does not even have network access.

## What is refused without a look

- Logins over SSH, and every program started from one.
- Other accounts on the same laptop, also when they use `su` or `pkexec`.
- System services and scheduled jobs.
- Requests while the lid is closed.
- A fake built-in camera. The real one is known by its place inside the laptop.

After five wrong faces in a row, only the password is accepted. The count survives a restart.

## How often someone else gets in

At the standard setting, about 1 in a million comparisons between different people passed. That was measured on 87 million pairs from a public photo collection called LFW. Those are ordinary photos, so results with infrared pictures may differ.

## Its history

Version 0.1 had serious holes. Another account could use your face to get administrator rights. Security audits found them and version 1.0 fixed them. All of it is written down in the [changelog](https://github.com/azvyae/sapa/blob/main/CHANGELOG.md).

Found a hole? Please [report it privately](https://github.com/azvyae/sapa/security/advisories/new). For the broader picture, read [is face unlock on Linux safe](/en/is-face-unlock-safe).
