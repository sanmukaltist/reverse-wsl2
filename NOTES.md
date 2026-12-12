# winvm 部署排障经验 (CachyOS/Arch + KVM/QEMU)

## Windows 11 IoT LTSC 安装: "A media driver your computer needs is missing"
- 真因往往不是缺磁盘驱动, 而是安装盘分区类型是 EFI System(ESP)。
  Windows 不给 ESP 分配盘符, Setup 读不到 sources/install.wim, 就误报缺驱动。
- 修复: sgdisk -t 1:0700 installer.raw  (分区类型改成 Microsoft Basic Data)
- 判断: WinPE 里 Shift+F10 开 cmd, 跑 diskpart -> list disk,
  能看到 Disk 0/1 就说明存储没问题, 是源/分区类型问题, 不是驱动。

## virtio-balloon 内存自动分配
- config.sh 的 RAM 是上限; systemd 定时器每分钟跑 winvm mem auto 按宿主压力调。
- 必须先装 virtio-win 驱动(挂 virtio-win.iso, 跑 virtio-win-guest-tools.exe)。
  没装驱动时 winvm mem auto 的 balloon 命令会卡死 QEMU 监视器并堆积卡死进程。
- 公式: 宿主可用<4GB 缩到2GB; >16GB 扩到RAM上限; 其余 4GB。

## 其它
- GUI 启动器: ~/.local/share/applications/winvm-{rdp,view,suspend}.desktop (也复制到桌面)
- 磁盘用 raw 或 qcow2 均可; edk2-ovmf 用系统默认即可。
