#!/usr/bin/python3
"""Walks through the setup app with a stand-in helper. Needs a display, e.g. xvfb-run.

Pass a directory to save screenshots there (uses ImageMagick's `import`).
"""
import importlib.machinery
import importlib.util
import os
import subprocess
import sys
import tempfile
import time

here = os.path.dirname(os.path.realpath(__file__))
shots = sys.argv[1] if len(sys.argv) > 1 else None
stub = tempfile.mkdtemp()
os.symlink(os.path.join(here, "fake-pkexec"), os.path.join(stub, "pkexec"))
os.environ["PATH"] = stub + ":" + os.environ["PATH"]

sys.dont_write_bytecode = True
loader = importlib.machinery.SourceFileLoader("app", os.path.join(here, "../app/sapa-setup"))
app = importlib.util.module_from_spec(importlib.util.spec_from_loader("app", loader))
loader.exec_module(app)
context = app.GLib.MainContext.default()


def spin(seconds):
    end = time.monotonic() + seconds
    while time.monotonic() < end:
        while context.pending():
            context.iteration(False)
        time.sleep(0.005)


def until(what, condition, timeout=8):
    end = time.monotonic() + timeout
    while not condition():
        if time.monotonic() > end:
            sys.exit(f"FAILED: {what}, page is {tag()}")
        spin(0.02)
    print("ok:", what)


def shot(name):
    if shots:
        spin(0.5)
        subprocess.run(["import", "-window", "root", f"{shots}/{name}.png"], check=True)


def tag():
    return window.nav.get_visible_page().get_tag()


application = app.App()
application.register()
application.activate()
window = application.get_active_window()
spin(1)
shot("welcome")

window.start.emit("clicked")
until("scan starts by itself", lambda: tag() == "camera" and window.busy == "scan")
spin(0.3)
window.nav.pop()
until("going back is possible", lambda: tag() == "welcome")
until("the scan ends", lambda: not window.busy)
window.start.emit("clicked")
until("starting again works", lambda: tag() == "camera")
until("camera found", lambda: window.scan_next.get_visible() and not window.busy)
shot("camera")

window.scan_next.emit("clicked")
until("learning the face", lambda: tag() == "face" and window.face_bar.get_fraction() > 0.3)
until("face is marked", lambda: window.face_preview.box.get_visible())
shot("face")
until("keyring page follows", lambda: tag() == "password")
window.password.set_text("wrong")
window.password_save.emit("clicked")
until("wrong password is explained", lambda: "not your login password" in window.password_note.get_label())
shot("password")
window.password.set_text("right")
window.password_save.emit("clicked")
until("test page follows", lambda: tag() == "test")
until("password is not kept in the entry", lambda: window.password.get_text() == "")
until("recognised", lambda: window.test_done.get_visible())
shot("test")
window.test_done.emit("clicked")
until("home page shows it is on", lambda: tag() == "home" and window.enabled.get_active())
shot("home")

window.switches["admin"].set_active(False)
until("switch is saved", lambda: not window.busy and window.status["config"]["admin"] is False)
window.enabled.set_active(False)
until("face unlock goes off", lambda: not window.busy and window.status["enabled"] is False)
window.helper.process.terminate()
until("survives a lost helper", lambda: tag() == "welcome" and window.helper is None)

os.environ["FAKE_SELF_LIT"] = "1"
window.start.emit("clicked")
until("a camera without a control asks about its light", lambda: tag() == "camera" and window.scan_lit.get_visible())
window.scan_lit.emit("clicked")
until("the answer is enough", lambda: window.scan_next.get_visible() and not window.scan_lit.get_visible())
print("PASSED")
