#!/usr/bin/python3
"""Runs a command and shows polkit's dialog for it, the way desktops do.

Usage: polkit-agent.py COMMAND...   The answer to every password prompt is Cancel.
"""
import getpass
import os
import subprocess
import sys

import gi

gi.require_version("Polkit", "1.0")
gi.require_version("PolkitAgent", "1.0")
from gi.repository import Gio, GLib, Polkit, PolkitAgent  # noqa: E402

XML = """<node><interface name="org.freedesktop.PolicyKit1.AuthenticationAgent">
<method name="BeginAuthentication"><arg type="s"/><arg type="s"/><arg type="s"/><arg type="a{ss}"/><arg type="s"/><arg type="a(sa{sv})"/></method>
<method name="CancelAuthentication"><arg type="s"/></method></interface></node>"""
PATH = "/org/freedesktop/PolicyKit1/AuthenticationAgent"
sessions = []


def called(_bus, _sender, _path, _interface, method, args, call):
    if method != "BeginAuthentication":
        call.return_value(None)
        return
    session = PolkitAgent.Session.new(Polkit.UnixUser.new_for_name(getpass.getuser()), args[4])
    sessions.append(session)
    state = {"open": True}

    def cancel(*_):
        if state.pop("open", None):
            session.cancel()
            call.return_dbus_error("org.freedesktop.PolicyKit1.Error.Cancelled", "cancelled")

    def completed(*_):
        if state.pop("open", None):
            call.return_value(None)

    session.connect("show-info", lambda _, text: print("info:", text, flush=True))
    session.connect("request", lambda *_: GLib.idle_add(cancel))
    session.connect("completed", completed)
    session.initiate()


bus = Gio.bus_get_sync(Gio.BusType.SYSTEM)
bus.register_object(PATH, Gio.DBusNodeInfo.new_for_xml(XML).interfaces[0], called, None, None)
me = Polkit.UnixProcess.new_for_owner(os.getpid(), 0, os.getuid())
fields = {
    "pid": GLib.Variant("u", me.get_pid()),
    "start-time": GLib.Variant("t", me.get_start_time()),
    "uid": GLib.Variant("i", me.get_uid()),
}
bus.call_sync(
    "org.freedesktop.PolicyKit1",
    "/org/freedesktop/PolicyKit1/Authority",
    "org.freedesktop.PolicyKit1.Authority",
    "RegisterAuthenticationAgent",
    GLib.Variant("((sa{sv})ss)", (("unix-process", fields), "C", PATH)),
    None,
    0,
    -1,
    None,
)
loop = GLib.MainLoop()
program = subprocess.Popen(sys.argv[1:])
GLib.timeout_add(100, lambda: program.poll() is None or loop.quit())
loop.run()
sys.exit(program.returncode)
