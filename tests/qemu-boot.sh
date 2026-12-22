#!/bin/sh
# tests/qemu-boot.sh IMAGE  -> lulus jika image boot UEFI dari USB sampai NONOS-READY.
set -eu
IMG=$1
T=$(mktemp -d)
cp /usr/share/OVMF/OVMF_VARS_4M.fd $T/vars.fd
accel=tcg; [ -w /dev/kvm ] && accel=kvm
echo "accel=$accel timeout=${TIMEOUT:-600}s mem=${MEM:-4096}M"
qemu-system-x86_64 -machine q35,accel=$accel -m ${MEM:-4096} -smp 2 -display none -monitor none \
    -drive if=pflash,format=raw,readonly=on,file=/usr/share/OVMF/OVMF_CODE_4M.fd \
    -drive if=pflash,format=raw,file=$T/vars.fd \
    -device qemu-xhci -drive id=d,if=none,format=raw,snapshot=on,file="$IMG" \
    -device usb-storage,drive=d,bootindex=1 -nic user,model=e1000e -serial file:$T/serial.log &
pid=$!
ok=1
i=0
while [ $i -lt ${TIMEOUT:-600} ] && kill -0 $pid 2>/dev/null; do
    grep -q NONOS-READY $T/serial.log 2>/dev/null && { ok=0; break; }
    sleep 2; i=$((i+2))
    [ $((i % 60)) -eq 0 ] && echo "menunggu boot... ${i}s (serial.log $(wc -c < $T/serial.log 2>/dev/null || echo 0) byte)"
done
kill $pid 2>/dev/null || true
tail -n 100 $T/serial.log
rm -rf $T
[ $ok -eq 0 ] && echo "LULUS (${i}s)" || echo "GAGAL"
exit $ok
