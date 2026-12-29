# Everything the package tests need, so each run starts with the test itself.
# BASE is an Ubuntu, Debian, Fedora, AlmaLinux or Arch Linux image.
ARG BASE=ubuntu:24.04
FROM ${BASE} AS base
ENV DEBIAN_FRONTEND=noninteractive
RUN if command -v apt-get >/dev/null; then \
        apt-get update -qq && apt-get install -y -qq --no-install-recommends \
        libgcc-s1 libpam0g libpam-runtime libpam-modules-bin systemd polkitd pkexec python3 python3-gi gir1.2-polkit-1 gir1.2-gtk-4.0 gir1.2-adw-1 \
        pamtester sudo procps gnome-keyring libpam-gnome-keyring dbus dbus-daemon libglib2.0-bin; \
    elif command -v pacman >/dev/null; then \
        pacman -Syu --noconfirm --needed pam pambase polkit systemd python python-gobject gtk4 libadwaita \
        sudo procps-ng util-linux gnome-keyring dbus glib2 diffutils && \
        echo '%wheel ALL=(ALL:ALL) ALL' > /etc/sudoers.d/wheel && chmod 440 /etc/sudoers.d/wheel; \
    else \
        { ! grep -q almalinux /etc/os-release || { dnf install -yq epel-release && dnf config-manager --set-enabled crb; }; } && \
        dnf install -yq --setopt=install_weak_deps=False \
        pam authselect systemd polkit python3 python3-gobject gtk4 libadwaita \
        pamtester sudo procps-ng util-linux passwd gnome-keyring gnome-keyring-pam dbus-daemon glib2 rpm-build diffutils; \
    fi >/dev/null

# With a running systemd and SSH, for tests/sessions.sh.
FROM base AS sessions
RUN if command -v apt-get >/dev/null; then \
        apt-get install -y -qq --no-install-recommends systemd-sysv libpam-systemd dbus-user-session openssh-server openssh-client kbd; \
    elif command -v pacman >/dev/null; then \
        pacman -S --noconfirm --needed openssh kbd; \
    else \
        dnf install -yq --setopt=install_weak_deps=False systemd-pam dbus-broker openssh-server openssh-clients kbd && \
        systemctl unmask systemd-logind.service; \
    fi >/dev/null
CMD ["/sbin/init"]
