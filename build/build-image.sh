#!/bin/sh
# Dijalankan di dalam kontainer alpine:3.25 sebagai root, repo ada di /src.
set -eu
SRC=$(cd "$(dirname "$0")/.." && pwd)
R=/tmp/rootfs
apk add --no-cache cargo squashfs-tools mtools dosfstools sgdisk grub grub-efi cpio zstd kmod busybox-static

CARGO_TARGET_DIR=/tmp/target cargo build --release --manifest-path "$SRC/Cargo.toml" -p non-hw -p non-boot

rm -rf $R; mkdir -p $R/etc/apk
cp /etc/apk/repositories $R/etc/apk/
cp -r /etc/apk/keys $R/etc/apk/
apk add --root $R --initdb --no-cache \
    alpine-base linux-lts linux-firmware eudev udev-init-scripts udev-init-scripts-openrc \
    dbus networkmanager networkmanager-cli networkmanager-tui networkmanager-wifi wpa_supplicant bluez \
    doas bash nodejs npm git curl ripgrep libgcc libstdc++ ca-certificates nano

cp -r $SRC/rootfs/. $R/
mkdir -p $R/etc/non/profiles
cp $SRC/profiles/*.toml $R/etc/non/profiles/
install -m755 /tmp/target/release/non-hw /tmp/target/release/non-boot $R/usr/local/bin/
chmod 755 $R/usr/local/bin/* $R/etc/local.d/*.start

svc() { level=$1; shift; for s in "$@"; do
    [ -e $R/etc/init.d/$s ] || { echo "layanan $s tidak ada"; exit 1; }
    ln -sf /etc/init.d/$s $R/etc/runlevels/$level/$s; done; }
svc sysinit devfs dmesg udev udev-trigger udev-settle
svc boot modules hostname bootmisc sysctl syslog
svc default dbus networkmanager bluetooth local
svc shutdown killprocs mount-ro

echo non-os > $R/etc/hostname
: > $R/etc/fstab
chroot $R adduser -D -s /bin/bash non
chroot $R addgroup non wheel
chroot $R passwd -d non
sed -i 's|^tty1::.*|tty1::respawn:/sbin/getty -n -l /usr/local/bin/non-autologin 38400 tty1|' $R/etc/inittab

KVER=$(ls $R/lib/modules | head -n1)
mkdir -p $SRC/out
sh $SRC/build/assemble.sh $R $R/boot/vmlinuz-lts $R/lib/modules/$KVER /bin/busybox.static /tmp/nonos.img
cp /tmp/nonos.img $SRC/out/nonos.img
