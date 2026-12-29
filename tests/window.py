#!/usr/bin/python3
"""Moves the slider of the asking window with a stand-in service. Needs a display, e.g. xvfb-run."""
import importlib.machinery
import importlib.util
import json
import os
import socket
import sys
import time

here = os.path.dirname(os.path.realpath(__file__))
sys.dont_write_bytecode = True
loader = importlib.machinery.SourceFileLoader("ask", os.path.join(here, "../app/sapa-window"))
ask = importlib.util.module_from_spec(importlib.util.spec_from_loader("ask", loader))
loader.exec_module(ask)
ask.Gtk.init()
ask.loop = ask.GLib.MainLoop()
context = ask.GLib.MainContext.default()
service, line = socket.socketpair()
service.setblocking(False)


def spin(seconds):
    end = time.monotonic() + seconds
    while time.monotonic() < end:
        while context.pending():
            context.iteration(False)
        time.sleep(0.005)


def heard():
    try:
        return service.recv(1000).decode()
    except BlockingIOError:
        return ""


def check(what, ok):
    if not ok:
        sys.exit(f"FAILED: {what}")
    print("ok:", what)


class Finger:
    """Stands in for the gesture and moves the way a hand does."""

    def set_state(self, state):
        self.state = state

    def slide(self, share, start=30):
        self.state = None
        slider.grab(self, start, 30)
        if self.state != ask.Gtk.EventSequenceState.CLAIMED:
            return
        for step in range(1, 11):
            slider.move(self, slider.travel * share * step / 10, 0)
            spin(0.01)
        slider.let_go()


card = {"uid": 1, "who": "Agent", "what": "sudo true\n" * 40, "why": "A reason", "folder": "/tmp", "seconds": 60}
window = ask.Window(card, line)
slider, finger = window.slider, Finger()
ask.listen(line, window)
window.present()
spin(0.5)
check("says that it is on the screen", heard() == "ready\n")
check("a long command does not push the slider off the screen", window.get_height() < 600)

finger.slide(0.3)
check("letting go early does nothing", heard() == "" and not slider.locked)
spin(0.8)
check("and the face goes back", slider.x == 0)
finger.slide(1, start=300)
check("only the face can be dragged", heard() == "" and slider.x == 0)
for key in (ask.Gdk.KEY_Return, ask.Gdk.KEY_space, ask.Gdk.KEY_Escape):
    slider.key(None, key, 0, 0)
check("typing does nothing", heard() == "")

finger.slide(0.6)
answer = heard().split()
check("a slide past the middle is a yes", answer[0] == "yes" and 50 < int(answer[1]) < 5000)
finger.slide(1)
check("one yes is enough", heard() == "")
service.sendall(json.dumps({"state": "again", "text": "Face not recognised"}).encode() + b"\n")
spin(0.8)
check("another try starts from the left", slider.x == 0 and not slider.locked)
for _ in range(4):
    slider.key(None, ask.Gdk.KEY_Right, 0, 0)
check("the arrow keys work too", heard().startswith("yes "))
service.sendall(b'{"state": "look", "text": "Look"}\n{"state": "done", "text": "Approved"}\n')
spin(0.3)
window.close()
check("closing after a yes is not a no", window.over and heard() == "")

window = ask.Window(dict(card, why=None, folder=None, what=""), line)
window.present()
spin(0.2)
heard()
window.decline.emit("clicked")
check("declining says so", heard() == "no\n")
print("PASSED")
