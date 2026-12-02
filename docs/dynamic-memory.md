# winvm 动态内存方案（virtio-balloon）

目标：让 Windows 虚拟机内存**按需伸缩**（像 WSL2 的动态回收），而不是固定 12G。

## 现状
- `run_win.sh` 里 `-m 12288`（固定 12G），无 balloon。
- 后果：运行期间一直占 12G；`SIGSTOP` 挂起也只是冻结进程、**不释放内存**，只有 `down` 才释放。

## 目标
- Windows 装 balloon 驱动后，内存随负载伸缩：空闲缩到 ~2G，重活才涨回上限。
- 宿主内存吃紧时自动回收；宿主空闲时按需给回。

## 实施步骤

### A. QEMU 加 balloon 设备（Linux 侧）
改 `run_win.sh`：
- 加 `-device virtio-balloon-pci,id=balloon0`
- `-m 12288` 当作**上限**，初始给适中值（如 `-m 6144`，可再调）
- 已具备 `-monitor unix:$MONITOR`，后续用它控制

### B. Windows 装 balloon 驱动（Guest 侧）
1. 准备 virtio-win ISO（仓库外已有 `windows-11/virtio-win.iso`，或用 quickget 下载）
2. 把该 ISO 挂进虚拟机（临时加一行 `-drive file=.../virtio-win.iso,media=cdrom` 或 RDP 里手动挂载）
3. Windows 设备管理器 → 找到「未知设备 / 其他设备里的 PCI Device」→ 右键更新驱动 → 浏览选 `Balloon\w10\amd64`
4. 确认出现「VirtIO Balloon Driver」
5. 验证：QEMU monitor 发 `balloon 4096`，宿主 `free -h` 看 qemu 进程 RSS 应下降

### C. 动态控制逻辑（Linux 侧，Rust）
控制通道 = QEMU monitor 套接字（unix socket），发送：
- `balloon 2048` → 回收，VM 只剩 2G
- `balloon 8192` → 还回（上限内）
（用 `socat - UNIX-CONNECT:$MONITOR` 或 `nc -U` 发命令）

给 `winvm` 加子命令：
- `winvm mem <MB>`     手动设定 VM 内存目标
- `winvm mem auto`     开启自动模式（守护进程/定时器）：
  - 每 10s 读 `/proc/meminfo` 的 `MemAvailable`
  - 宿主可用内存 < 阈值(如 4G) → 缩小 balloon（回收给宿主）
  - 宿主内存充足且 VM 空闲 → 保持小内存；宿主空闲 → 可放宽

### D. 空闲彻底释放（进阶，二选一）
现在的 SIGSTOP 挂起不释放内存。要真正释放：
- 方案①（简单）：空闲 > N 分钟 → `winvm down`（关机释放全部），下次 `up` 冷启动 30~60s
- 方案②（快恢复）：Windows 开休眠(Hibernate)，恢复 10~20s、内存全释放
- 推荐先①，够用；要「秒回」再上②

### E. 收尾
- 更新 `run_win.sh` / `config.sh` / `README.md`
- 重新编译 `winvm`、提交 git、推到 `reverse-wsl2`

## 验收标准
- [ ] 空闲时宿主 `free -h` 里 qemu 只占 ~2G
- [ ] 重活时能涨回上限
- [ ] 宿主内存低时自动缩 VM
- [ ] `winvm mem` / `winvm status` 正常工作
