# Everything the package tests need, so each run starts with the test itself.
ARG BASE=ubuntu:24.04
FROM ${BASE} AS base
ENV DEBIAN_FRONTEND=noninteractive
RUN apt-get update -qq && apt-get install -y -qq --no-install-recommends \
    libgcc-s1 libpam0g libpam-runtime libpam-modules-bin systemd polkitd pkexec python3 python3-gi gir1.2-gtk-4.0 gir1.2-adw-1 \
    pamtester sudo procps gnome-keyring libpam-gnome-keyring dbus dbus-daemon libglib2.0-bin >/dev/null

# With a running systemd and SSH, for tests/sessions.sh.
FROM base AS sessions
RUN apt-get install -y -qq --no-install-recommends systemd-sysv libpam-systemd dbus-user-session openssh-server openssh-client kbd >/dev/null
CMD ["/sbin/init"]
