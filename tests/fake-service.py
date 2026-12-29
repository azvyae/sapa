#!/usr/bin/python3
"""Stands in for the Sapa service so the PAM module can be tested without a camera.

Usage: fake-service.py MODE [HEX]   MODE: ok, ask, no, hang, garbage
Requests are appended to /tmp/requests.
"""
import os
import socket
import sys
import time

mode, secret = sys.argv[1], sys.argv[2] if len(sys.argv) > 2 else "-"
os.makedirs("/run/sapa", exist_ok=True)
path = "/run/sapa/sapa.sock"
if os.path.exists(path):
    os.unlink(path)
server = socket.socket(socket.AF_UNIX)
server.bind(path)
os.chmod(path, 0o666)
server.listen()
while True:
    s, _ = server.accept()
    line = s.recv(8192).decode()
    with open("/tmp/requests", "a") as f:
        f.write(line)
    try:
        if line.startswith("PASS"):
            s.sendall(b"DONE\n")
        elif mode == "ok":
            s.sendall(f"WAIT\nOK {secret}\n".encode())
        elif mode == "ask":
            # Longer than the module waits for anything but a person.
            s.sendall(b"ASK\n")
            time.sleep(11)
            s.sendall(f"WAIT\nOK {secret}\n".encode())
        elif mode == "no":
            s.sendall(b"WAIT\nNO mismatch\n")
        elif mode == "garbage":
            s.sendall(b"\xff\xfe\x00" * 1000)
        else:
            time.sleep(60)
    except OSError:
        pass
    s.close()
