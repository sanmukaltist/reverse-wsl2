# winvm —— 反向 WSL2：Linux 里的按需 Windows

在 Linux 上跑一个**按需的 Windows KVM 虚拟机**，专门承载「只有 Windows 才有」的驱动/软件：
RGB 灯控、天文相机/赤道仪、以及任意 `.exe` / GUI 图形化操作，完整享用 Win 生态。

> 与 WSL2 相反：WSL 是 Windows 里跑 Linux；这里是 Linux 里跑 Windows，同样「按需启动、空闲挂起」。

## 特性
- **按需 + 秒级挂起**：`winvm up` 后台启动；`winvm suspend` 用 SIGSTOP 冻结（CPU≈0、内存保留）；`winvm resume` 秒回。
- **USB 直通**：`config.sh` 里 `USB_DEVICES=(VID:PID ...)`，一行一个设备。
- **无缝 GUI**：RDP 端口已转发，Remmina 连 `127.0.0.1:3389`（剪贴板共享）；或 `winvm rdp` / `winvm view`。
- **无人值守安装**：Win11 LTSC Eval ISO + `autounattend.iso` 全自动装。

## 文件
| 文件 | 说明 |
|---|---|
| `run_win.sh` | QEMU 启动脚本（读 config.sh）|
| `config.sh` | 参数：资源/磁盘/ISO/USB 直通/端口 |
| `src/main.rs` | Rust 控制器，编译出 `winvm` |
| `build.sh` | 一键编译 `winvm` |
| `usb.rules` | udev 规则（USB 直通权限）|

## 快速开始
```bash
# 0) 准备: 云 Win11 LTSC Eval ISO 到本目录; 建磁盘
qemu-img create -f qcow2 disk.qcow2 64G

# 1) 编译控制器
./build.sh

# 2) USB 直通权限(一次性)
sudo cp usb.rules /etc/udev/rules.d/99-winvm.rules
sudo udevadm control --reload-rules && sudo udevadm trigger

# 3) 启动(首次会从 ISO 无人值守装系统)
./winvm up
./winvm view   # VNC 看进度; 装完后用 ./winvm rdp 无缝用
```

## USB 直通（核心）
`config.sh` 的 `USB_DEVICES=(VID:PID ...)`：
- 七彩虹主板 RGB 控制器：`2f4c:1020`
- 天文相机 / 赤道仪等：`lsusb` 查 VID:PID 填进去 → `winvm down && winvm up`
> 必须先装 `usb.rules`（否则用户态 QEMU 抢不到设备）。

## 挂起 / 恢复 / 开机自启
```bash
./winvm suspend   # 挂起(释放CPU)
./winvm resume    # 恢复
./winvm down      # 结束(建议在 Windows 里正常关机更干净)
./winvm status    # 状态
```

## 其它机器复用（如笔记本天文用途）
1. 克隆本仓库；2. 改 `config.sh` 的 `USB_DEVICES` 为你的设备；3. `./build.sh && ./winvm up`。
> ISO / qcow2 / 固件都是大二进制，不进 git（已 `.gitignore`），在新机器自行准备。

## 故障排查
- USB 直通不识别：确认装了 `usb.rules` + `udevadm trigger`，然后 `winvm down && winvm up`。
- RDP 连不上：`winvm status` 确认 running，端口 3389 没被占。
- 卡安装：VNC 里看 autounattend 是否被识别（`-boot order=c,once=d` 首次从光盘启动）。

## 动态内存 (virtio-balloon)
`RAM` 是上限；装好 balloon 驱动后内存按需伸缩：
```bash
winvm mem 2048   # guest 可用内存压到 2G(balloon 回收给宿主)
winvm mem auto   # 按宿主内存压力自动调(空闲自动缩)
```
自动模式由 `winvm-mem-auto.timer` 每分钟触发（已 enable）。宿主可用<4G→缩到2G，>16G→给回上限。
启用前需在 Windows 装 balloon 驱动（virtio-win.iso 的 `Balloon\w10\amd64`，见 docs/dynamic-memory.md）。
