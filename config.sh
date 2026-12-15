# winvm 配置 —— 改这里后: winvm down && winvm up 重启生效
RAM=12288          # MB —— 上限; virtio-balloon 空闲时自动回收(见 winvm mem)
VCPUS=8            # 建议桌面/灯控/天文用 4 更省
ISO=/home/sanmu/winvm/Win11_LTSC_Eval_en-us.iso
AUTOUNATTEND=/home/sanmu/winvm/autounattend.iso
DISK=/home/sanmu/winvm/disk.raw
INSTALLER=/home/sanmu/winvm/installer.img
OVMF_CODE=/home/sanmu/winvm/OVMF_CODE.fd
OVMF_VARS=/home/sanmu/winvm/OVMF_VARS.fd
RDP_PORT=3389
VNC_PORT=1          # -> 127.0.0.1:5901
PIDFILE=/home/sanmu/winvm/win11.pid
MONITOR=/home/sanmu/winvm/win11.mon
# virtio-win 驱动 ISO(装完系统后装 balloon/网卡等驱动用)
VIRTIO_WIN_ISO=/home/sanmu/winvm/virtio-win.iso
# USB 直通 (VID:PID): 七彩虹RGB; 天文相机/赤道仪用 lsusb 查后加
USB_DEVICES=()
GAMES_DISK=/home/sanmu/winvm/games.qcow2
