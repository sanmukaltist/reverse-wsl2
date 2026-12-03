//! winvm —— 反向 WSL2: KVM Windows 虚拟机控制器 (PID + SIGSTOP/SIGCONT + virtio-balloon)
use std::env;
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::Duration;

const DIR: &str = "/home/sanmuk/winvm";
const PIDFILE: &str = "/home/sanmuk/winvm/win11.pid";
const MONITOR: &str = "/home/sanmuk/winvm/win11.mon"; // 与 config.sh 一致
const VNC_PORT: u16 = 5901;
const RDP_PORT: u16 = 3389;

fn read_pid() -> Option<i32> { std::fs::read_to_string(PIDFILE).ok()?.trim().parse().ok() }
fn alive(pid: i32) -> bool { Path::new(&format!("/proc/{pid}")).exists() }
fn running() -> Option<i32> { read_pid().filter(|&p| alive(p)) }

fn start_detached() {
    let script = format!("{DIR}/run_win.sh");
    let _ = Command::new("setsid").arg("bash").arg(&script)
        .stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn();
}
fn sig(pid: i32, s: &str) { let _ = Command::new("kill").args(["-s", s, &pid.to_string()]).status(); }

// 读 config.sh 的 RAM 上限(避免与常量不同步)
fn ram_max_mb() -> u32 {
    if let Ok(s) = std::fs::read_to_string(format!("{DIR}/config.sh")) {
        for line in s.lines() {
            if let Some(v) = line.strip_prefix("RAM=") {
                if let Ok(mb) = v.split('#').next().unwrap_or("").trim().parse::<u32>() { return mb; }
            }
        }
    }
    12288
}
fn host_mem_available_mb() -> u32 {
    if let Ok(s) = std::fs::read_to_string("/proc/meminfo") {
        for line in s.lines() {
            if let Some(v) = line.strip_prefix("MemAvailable:") {
                return v.split_whitespace().next().and_then(|x| x.parse::<u32>().ok()).unwrap_or(0) / 1024;
            }
        }
    }
    0
}
// 设 guest 可用内存(内部换算成 balloon 大小)
fn balloon_set(usable_mb: u32) -> Result<String, String> {
    let balloon = ram_max_mb().saturating_sub(usable_mb);
    let mut s = UnixStream::connect(MONITOR).map_err(|e| format!("连不上 monitor(VM没在跑?): {e}"))?;
    s.set_read_timeout(Some(Duration::from_secs(2))).ok();
    let _ = s.write_all(format!("balloon {balloon}\n").as_bytes());
    let mut buf = [0u8; 256];
    let _ = s.read(&mut buf);
    Ok(format!("guest可用={usable_mb}MB (balloon={balloon}MB, 上限{}MB) 回显:{}", ram_max_mb(), String::from_utf8_lossy(&buf).trim()))
}

fn mem(sub: Option<&str>) {
    match sub {
        Some("auto") | None => {
            if running().is_none() { return; } // 没跑就静默(定时器每分钟调用)
            let avail = host_mem_available_mb();
            let target = if avail < 4096 { 2048 } else if avail > 16384 { ram_max_mb() } else { 4096.min(ram_max_mb()) };
            println!("宿主可用{avail}MB → {}", balloon_set(target).unwrap_or_else(|e| e));
        }
        Some(mbs) => match mbs.parse::<u32>() {
            Ok(mb) => match balloon_set(mb) { Ok(m) => println!("{m}"), Err(e) => println!("{e}") },
            Err(_) => println!("用法: winvm mem <MB|auto>"),
        },
    }
}

fn help() {
    println!("winvm —— 反向 WSL2 (KVM Windows 虚拟机)\n\
  winvm up        后台启动\n\
  winvm view      VNC 画面\n\
  winvm rdp       RDP 无缝\n\
  winvm suspend   挂起 / resume 恢复\n\
  winvm down      关机\n\
  winvm status    状态\n\
  winvm mem <MB>  设定 guest 可用内存(balloon回收)\n\
  winvm mem auto  按宿主内存压力自动调整\n\
改配置: config.sh → build.sh");
}

fn main() {
    let a: Vec<String> = env::args().skip(1).collect();
    let cmd = a.first().map(|s| s.as_str()).unwrap_or("status");
    match cmd {
        "up" | "start" => match running() { Some(p) => println!("已在运行 (pid {p})"), None => { start_detached(); println!("启动中…"); } },
        "view" | "vnc" => { if running().is_none() { start_detached(); } let url = format!("vnc://127.0.0.1:{VNC_PORT}"); let _ = Command::new("virt-viewer").arg(&url).arg("--wait").status(); }
        "rdp" => { if running().is_none() { start_detached(); } let addr = format!("/v:127.0.0.1:{RDP_PORT}"); let st = Command::new("xfreerdp").arg(&addr).arg("+clipboard").arg("/dynamic-resolution").status(); if st.is_err() { println!("xfreerdp 未装, 用 Remmina 连 127.0.0.1:{RDP_PORT}"); } }
        "suspend" | "pause" => match running() { Some(p) => { sig(p, "STOP"); println!("已挂起 (pid {p})"); } None => println!("未在运行") },
        "resume" => match running() { Some(p) => { sig(p, "CONT"); println!("已恢复 (pid {p})"); } None => println!("未在运行") },
        "down" | "stop" => match running() { Some(p) => { sig(p, "TERM"); println!("已结束 (pid {p})"); } None => println!("未在运行") },
        "status" => match running() { Some(p) => println!("running (pid {p})"), None => println!("stopped") },
        "mem" => mem(a.get(1).map(|s| s.as_str())),
        _ => help(),
    }
}
