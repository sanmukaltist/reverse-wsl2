# winapp —— 反向WSL 无缝应用集成

让 Windows 程序"像 Linux 原生应用一样"在 Linux 桌面上运行。

## 命令
- winapp desktop             全屏无缝进入 Windows 桌面 (Ctrl+Alt+Enter 切换)
- winapp install 文件.exe    把安装包放进 Windows 共享盘并进入安装
- winapp shortcut 名字       生成 Linux 桌面快捷方式

## 原理
- 用 freeRDP3 的 /drive: 磁盘重定向, 把 ~/winvm/shared 暴露为 Windows 里的网络位置
- 安装包/文件都走这个共享盘, 应用实际运行在 Windows 虚拟机里
- 显示与输入通过 RDP 无缝回传 Linux

## 限制(重要)
真正的"单个窗口漂浮"= RemoteApp, 需要 Windows Server/企业版的 RDS 会话主机。
Windows 11 专业版不支持 RemoteApp, 因此用"全屏无缝 RDP"代替(体验接近但非逐窗口)。
若日后升级到 Server/企业版, 可改用 freeRDP 的 /app: program:cmd: 实现真逐窗口。

## 桌面快捷方式模板
把下面保存为 名字.desktop 放桌面(或 ~/.local/share/applications/):
[Desktop Entry]
Type=Application
Name=记事本
Exec=/home/sanmu/winvm/winapp desktop
Icon=windows
Terminal=false

## 固定虚拟桌面(切工作区 = 切系统)
- KDE 已配 2 个虚拟桌面: Linux(1) + Windows(2), Ctrl+F1/F2 切换
- KWin 窗口规则(kwinrulesrc)把 xfreerdp/virt-viewer 窗口钉到桌面2
- 若规则没抓到, 到 系统设置→窗口管理→窗口规则 改匹配

## 文件快传
- winapp push 文件  -> 复制到 ~/winvm/shared (Windows 里的 Shared 网络位置)
- winapp open 文件  -> 快传 + 进去打开/安装

## 其它实用功能
- 开机自启: ~/.config/autostart/winvm-autostart.desktop (登录后 winvm up)
- 右键"用 Windows 打开": .docx/.xlsx/.pdf 等 -> 打开方式里选, 交给 Windows
- 挂载磁盘: winvm-mount (只读, 需 VM 停止) / winvm-mount umount
- 通知转发: RDP 加 +toast, Windows 通知弹到 Linux

## 真·单窗口漂浮 (RemoteApp) —— 实测专业版可用!
- 实测: Win11 专业版其实支持 RAIL, 只是被 TSAppAllowList 挡住, 报 RAIL_EXEC_E_NOT_IN_ALLOWLIST
- 取消限制: 在 Windows 里合并 shared/allowlist.reg (双击->合并->是), 或 winapp enable-remoteapp
- 之后: winapp app "C:\Windows\System32\notepad.exe" 即单窗口漂浮
- 每个程序一个窗口, 像原生 Linux 应用一样

## 全屏↔Linux 切换
- 全屏里按 Ctrl+Alt+Enter 退出全屏, 再 Ctrl+F1 切回 Linux 桌面, Ctrl+F2 回 Windows
- 常用应用单窗口图标见 apps/ 目录(记事本/计算器/文件资源管理器)

## 退出 Windows / 回 Linux (万能按法)
- 按一下键盘 Win(Super/微软徽标)键 -> KDE 弹总览 -> 点 Linux 桌面
- 或直接 Alt+Tab 切窗口
- winapp desktop 已改为窗口化(带标题栏, 可点 X 关)

## 彻底融合: 边缘切换 + 共用任务栏
- 屏幕左边缘 -> 切到上一个桌面(Linux); 右边缘 -> 下一个桌面(Windows)
- 全屏 Windows 也在合成器控制下, 鼠标推边缘即可切回, 不会卡死
- 共用任务栏: 用 RemoteApp 单窗口(winapp app), 每个 Windows 应用=任务栏一个窗口, 和 Linux 混排
- 调整边缘动作: 系统设置 → 工作区行为 → 屏幕边缘

## C盘 = 512G 动态薄供给 (已全自动, 无D盘)
- 磁盘: disk.qcow2 (虚拟512G, 物理用多少占多少)
- 分区手术已完成: C=510.7G, WinRE 已移到盘尾(GUID保留, BCD有效)
- 以后再满: SUDO_PW=xxx GROW_GB=100 /home/sanmu/hybrid-desktop/hdm-grow
  (全自动: 关机->扩容->搬WinRE->ntfsresize->重启, 无需进Windows)
- disk.raw 保留为旧备份(12/15)
