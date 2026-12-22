#!/bin/sh
# assemble.sh ROOTFS KERNEL MODULES_DIR BUSYBOX_STATIC OUT.img
# Merakit disk UEFI (GPT + FAT32) tanpa loop device.
set -eu
[ $# -eq 5 ] || { echo "pakai: $0 ROOTFS KERNEL MODULES BUSYBOX OUT"; exit 2; }
ROOTFS=$1 KERNEL=$2 MODS=$3 BB=$4 OUT=$5
HERE=$(cd "$(dirname "$0")" && pwd)
KVER=$(basename "$MODS")
W=$(mktemp -d)
trap 'rm -rf "$W"' EXIT

mksquashfs "$ROOTFS" "$W/non.sqfs" -comp zstd -noappend -quiet -no-progress

IR=$W/ir
mkdir -p $IR/bin $IR/sbin $IR/dev $IR/proc $IR/sys $IR/media $IR/ro $IR/rw $IR/ram $IR/newroot $IR/lib/modules/$KVER
cp "$BB" $IR/bin/busybox
cp "$HERE/init" $IR/init
chmod 755 $IR/init $IR/bin/busybox
ln -s ../bin/modprobe $IR/sbin/modprobe
for d in drivers/usb drivers/scsi drivers/ata drivers/nvme drivers/block drivers/hid drivers/virtio \
         drivers/mmc drivers/input fs/fat fs/squashfs fs/overlayfs fs/nls lib crypto; do
    [ -d "$MODS/kernel/$d" ] || continue
    mkdir -p "$IR/lib/modules/$KVER/kernel/$d"
    cp -a "$MODS/kernel/$d/." "$IR/lib/modules/$KVER/kernel/$d/"
done
cp "$MODS"/modules.order "$MODS"/modules.builtin* $IR/lib/modules/$KVER/
# busybox modprobe tidak membaca modul terkompresi (kernel Alpine: CONFIG_MODULE_DECOMPRESS tidak aktif)
find $IR/lib/modules -name '*.ko.gz' -exec gzip -dq {} +
find $IR/lib/modules -name '*.zst' -exec zstd -dq --rm {} +
depmod -b $IR "$KVER"
(cd $IR && find . | cpio -o -H newc --quiet | gzip -9) > $W/initramfs

cat > $W/early.cfg <<'CFG'
search --no-floppy --label NONOS_SYS --set=root
configfile /boot/grub.cfg
CFG
cat > $W/grub.cfg <<'CFG'
set timeout=3
set default=0
menuentry "non-OS" {
    linux /boot/vmlinuz console=ttyS0,115200 console=tty0
    initrd /boot/initramfs
}
menuentry "non-OS - salin ke RAM" {
    linux /boot/vmlinuz console=tty0 quiet non.toram=1
    initrd /boot/initramfs
}
menuentry "non-OS - profil Advan WorkPlus" {
    linux /boot/vmlinuz console=tty0 quiet non.profile=advan-workplus
    initrd /boot/initramfs
}
menuentry "non-OS - mode aman grafis" {
    linux /boot/vmlinuz console=tty0 nomodeset
    initrd /boot/initramfs
}
CFG
grub-mkstandalone -O x86_64-efi --modules="part_gpt fat search search_label configfile" -o $W/BOOTX64.EFI "boot/grub/grub.cfg=$W/early.cfg"

bytes=$(cat $W/non.sqfs $W/initramfs "$KERNEL" $W/BOOTX64.EFI | wc -c)
mib=$(( bytes / 1048576 + 128 ))
truncate -s ${mib}M $W/fat.img
mkfs.vfat -F 32 -n NONOS_SYS $W/fat.img >/dev/null
export MTOOLS_SKIP_CHECK=1
mmd -i $W/fat.img ::/EFI ::/EFI/BOOT ::/boot ::/non
mcopy -i $W/fat.img $W/BOOTX64.EFI ::/EFI/BOOT/BOOTX64.EFI
mcopy -i $W/fat.img "$KERNEL" ::/boot/vmlinuz
mcopy -i $W/fat.img $W/initramfs ::/boot/initramfs
mcopy -i $W/fat.img $W/grub.cfg ::/boot/grub.cfg
mcopy -i $W/fat.img $W/non.sqfs ::/non/non.sqfs

rm -f "$OUT"
truncate -s $(( mib + 2 ))M "$OUT"
sgdisk -n 1:2048:+${mib}M -t 1:ef00 -c 1:NONOS_SYS "$OUT" >/dev/null
dd if=$W/fat.img of="$OUT" bs=1M seek=1 conv=notrunc status=none
echo "Image jadi: $OUT ($(( mib + 2 )) MiB)"
