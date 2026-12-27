#!/usr/bin/python3
"""Runs polkit's helper the way polkit does and lets one account ask for another.

Usage (as root): ask-polkit.py ASKING-USER ADMIN
Polkit 127 and newer: systemd starts the helper as root on a socket the agent connects to.
Older: the agent runs a setuid helper. There descriptor 0 is chosen by the caller, so the
asking user also tries to pass a socket whose other end belongs to the admin.
"""
import os
import pwd
import socket
import stat
import subprocess
import sys

HELPER = "/usr/lib/polkit-1/polkit-agent-helper-1"
asking, admin = pwd.getpwnam(sys.argv[1]), pwd.getpwnam(sys.argv[2])


def become(user):
    os.setgroups([])
    os.setgid(user.pw_gid)
    os.setuid(user.pw_uid)


def listener(path, owner):
    """A socket opened by `owner`; the parent keeps running as root."""
    if os.path.exists(path):
        os.unlink(path)
    ready, go = os.pipe()
    pid = os.fork()
    if pid == 0:
        become(owner)
        s = socket.socket(socket.AF_UNIX)
        s.bind(path)
        os.chmod(path, 0o777)
        s.listen()
        os.write(go, b"x")
        c, _ = s.accept()
        c.sendall(b"cookie\n")
        c.settimeout(5)
        try:
            c.recv(100)
        except OSError:
            pass
        os._exit(0)
    os.read(ready, 1)


if os.stat(HELPER).st_mode & stat.S_ISUID:
    listener("/tmp/admin.sock", admin)
    if os.fork() == 0:
        become(asking)
        s = socket.socket(socket.AF_UNIX)
        s.connect("/tmp/admin.sock")
        os.dup2(s.fileno(), 0)
        os.execv(HELPER, [HELPER, admin.pw_name])
    os.wait()
else:
    server = socket.socket(socket.AF_UNIX)
    path = "/tmp/helper.sock"
    if os.path.exists(path):
        os.unlink(path)
    server.bind(path)
    os.chmod(path, 0o777)
    server.listen()
    if os.fork() == 0:
        become(asking)
        s = socket.socket(socket.AF_UNIX)
        s.connect(path)
        s.sendall(admin.pw_name.encode() + b"\ncookie\n")
        s.settimeout(5)
        try:
            while s.recv(100):
                pass
        except OSError:
            pass
        os._exit(0)
    c, _ = server.accept()
    subprocess.run([HELPER, "--socket-activated"], stdin=c, stdout=c, timeout=20)
