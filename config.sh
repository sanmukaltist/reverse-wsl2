# winvm 配置 —— 改这里后: winvm down && winvm up 重启生效
# 资源
RAM=12288          # MB
VCPUS=8
# 镜像/磁盘
ISO=/home/sanmuk/winvm/Win11_LTSC_Eval_zh-cn.iso
AUTOUNATTEND=/home/sanmuk/winvm/autounattend.iso
DISK=/home/sanmuk/winvm/disk.qcow2
# UEFI 固件
OVMF_CODE=/home/sanmuk/winvm/OVMF_CODE.fd
OVMF_VARS=/home/sanmuk/winvm/OVMF_VARS.fd
# 端口转发: 主机RDP -> 虚拟机3389; VNC 端口(1 -> 5901)
RDP_PORT=3389
VNC_PORT=1
# 控制文件
PIDFILE=/home/sanmuk/winvm/win11.pid
MONITOR=/home/sanmuk/winvm/win11.mon
# USB 直通 (VID:PID), 可多个:
#   七彩虹RGB控制器 = 2f4c:1020
#   天文相机(ZWO/QHY)与赤道仪(SkyWatcher/iOptron等): 用 `lsusb` 查 VID:PID 后加进来
USB_DEVICES=(2f4c:1020)
