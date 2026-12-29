# Packs a finished release build, see scripts/build-rpm.sh. The same binaries go into the .deb.
%global debug_package %{nil}
%global __os_install_post %{nil}
%global _build_id_links none

Name:           sapa
Version:        %{version}
Release:        1
Summary:        Face unlock with Windows Hello infrared cameras
License:        MIT AND Apache-2.0
URL:            https://github.com/azvyae/sapa
Vendor:         azvyae
ExclusiveArch:  x86_64

Requires:       pam
Requires:       authselect >= 1.4
Requires:       systemd >= 254
Requires:       /usr/bin/pkexec
Requires:       python3 >= 3.10
Requires:       python3-gobject
Requires:       gtk4 >= 4.14
Requires:       libadwaita >= 1.4
Requires:       (policycoreutils if selinux-policy-targeted)
Recommends:     tpm2-tss
Conflicts:      howdy
OrderWithRequires(post): selinux-policy-targeted

%description
Finds the laptop's infrared camera, switches its light on through the
documented Windows Hello control, and uses it for login, the lock screen,
sudo and app prompts. Can open the keyring at login as well.

%install
cp -a %{root}/. %{buildroot}/

%post
# Before the socket exists, so that it gets the right label.
if command -v semodule >/dev/null && [ -d /etc/selinux/targeted ]; then
    semodule -n -s targeted -X 200 -i /usr/share/selinux/packages/targeted/sapa.cil || echo "The SELinux rules were not installed, so the login screen may ask for the password only."
    if selinuxenabled; then load_policy; restorecon -RF /run/sapa 2>/dev/null || :; fi
fi
if [ "$1" -gt 1 ]; then
    sapa migrate || echo "Some Sapa settings were not updated. Open the app to check them."
fi
[ -d /run/systemd/system ] && systemctl daemon-reload || :
systemctl -q enable sapa.socket || :
if [ -d /run/systemd/system ]; then
    systemctl try-restart sapa.service || :
    systemctl restart sapa.socket || :
fi
[ "$1" -gt 1 ] || echo "Open Sapa from the app menu to set up face unlock."

%preun
if [ "$1" -eq 0 ]; then
    # Before the module leaves the disk, so logins never point at a missing file.
    sapa off || exit 1
    systemctl -q disable sapa.socket || :
    if [ -d /run/systemd/system ]; then
        systemctl stop sapa.socket sapa.service || :
    fi
fi

%postun
if [ "$1" -eq 0 ]; then
    if command -v semodule >/dev/null && [ -d /etc/selinux/targeted ]; then
        semodule -n -s targeted -X 200 -r sapa >/dev/null 2>&1 || :
        if selinuxenabled; then load_policy; fi
    fi
    [ -d /run/systemd/system ] && systemctl daemon-reload || :
    # Faces and the stored password go too.
    rm -rf /var/lib/sapa /etc/sapa
fi

# Our login profile is a copy with the face check added, so it follows updates of the original.
%triggerin -- authselect
sapa refresh || :

%files
/usr/bin/sapa
/usr/bin/sapa-setup
/usr/lib64/security/pam_sapa.so
/usr/lib/systemd/system/sapa.service
/usr/lib/systemd/system/sapa.socket
/usr/lib/systemd/system/sapa-window.socket
/usr/lib/systemd/system/sapa-window@.service
/usr/share/sapa
/usr/share/applications/dev.azvya.Sapa.desktop
/usr/share/icons/hicolor/scalable/apps/dev.azvya.Sapa.svg
/usr/share/polkit-1/actions/dev.azvya.sapa.policy
/usr/share/selinux/packages/targeted/sapa.cil
%license /usr/share/licenses/sapa
%dir %attr(0755, root, root) /etc/sapa
%dir %attr(0700, root, root) /var/lib/sapa
