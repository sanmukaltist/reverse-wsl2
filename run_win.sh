#!/usr/bin/env bash
# winvm/run_win.sh —— 启动 Windows 虚拟机
cd "$(dirname "$0")"
source ./config.sh

USB_ARGS=()
for d in "${USB_DEVICES[@]}"; do
  v="${d%:*}"; p="${d#*:}"
  USB_ARGS+=(-device "usb-host,vendorid=0x$v,productid=0x$p")
done

# virtio-win 仅当是真实 ISO(>1MB)才挂载(避开下载失败的假文件)
VIRTIO_CD=()
if [ -f "$VIRTIO_WIN_ISO" ] && [ "$(stat -c%s "$VIRTIO_WIN_ISO" 2>/dev/null || echo 0)" -gt 1000000 ]; then
  VIRTIO_CD=(-drive "file=$VIRTIO_WIN_ISO,media=cdrom,readonly=on")
fi

exec /usr/bin/qemu-system-x86_64 \
  -name win11 \
  -machine q35,accel=kvm \
  -cpu host \
  -smp "$VCPUS" \
  -m "$RAM" \
  -drive if=pflash,format=raw,readonly=on,file="$OVMF_CODE" \
  -drive if=pflash,format=raw,file="$OVMF_VARS" \
  -device ahci,id=sata \
  -drive file="$DISK",format=raw,if=none,id=disk0 \
  -device ide-hd,drive=disk0,bus=sata.0   -drive file="$GAMES_DISK",format=qcow2,if=none,id=disk2   -device ide-hd,drive=disk2,bus=sata.1 \
  -device qemu-xhci,id=xhci \
  -drive file="$INSTALLER",format=raw,if=none,id=disk1 \
  -device usb-storage,drive=disk1,bus=xhci.0,removable=on \
  "${VIRTIO_CD[@]}" \
  -netdev user,id=n0,hostfwd=tcp:0.0.0.0:${RDP_PORT}-:3389 \
  -device e1000e,netdev=n0 \
  -vga std \
  -display vnc=127.0.0.1:${VNC_PORT} \
  -monitor unix:"$MONITOR",server,nowait \
  -device virtio-balloon-pci,id=balloon0 \
  -device usb-tablet \
  "${USB_ARGS[@]}" \
  -rtc base=localtime,clock=host \
  -pidfile "$PIDFILE"
