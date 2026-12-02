//! winvm —— 反向 WSL2: KVM Windows 虚拟机控制器 (PID + SIGSTOP/SIGCONT)
use std::env;
use std::path::Path;
use std::process::{Command, Stdio};

const DIR: &str = "/home/sanmuk/winvm";
const PIDFILE: &str = "/home/sanmuk/winvm/win11.pid";
const VNC_PORT: u16 = 5901; // 对应 config.sh 的 VNC_PORT=1
const RDP_PORT: u16 = 3389;

fn read_pid() -> Option<i32> {
    std::fs::read_to_string(PIDFILE).ok()?.trim().parse().ok()
}
fn alive(pid: i32) -> bool { Path::new(&format!("/proc/{pid}")).exists() }
fn running() -> Option<i32> { read_pid().filter(|&p| alive(p)) }

fn start_detached() {
    let script = format!("{DIR}/run_win.sh");
    let _ = Command::new("setsid")
        .arg("bash").arg(&script)
        .stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null())
        .spawn();
}
fn sig(pid: i32, s: &str) { let _ = Command::new("kill").args(["-s", s, &pid.to_string()]).status(); }

fn help() {
    println!("winvm —— 反向 WSL2 (KVM Windows 虚拟机)\n\
  winvm up       后台启动\n\
  winvm view     打开 VNC 画面(未启动先启动)\n\
  winvm rdp      RDP 无缝连接(剪贴板共享, 推荐)\n\
  winvm suspend  挂起(冻结释放CPU) / resume 恢复\n\
  winvm down     结束(建议在 Windows 内正常关机)\n\
  winvm status   状态\n\
改配置(USB直通/资源): 编辑 config.sh → winvm down && winvm up");
}

fn main() {
    let a: Vec<String> = env::args().skip(1).collect();
    let cmd = a.first().map(|s| s.as_str()).unwrap_or("status");
    match cmd {
        "up" | "start" => match running() {
            Some(p) => println!("已在运行 (pid {p})"),
            None => { start_detached(); println!("启动中… 用 winvm view 或 winvm rdp 连接"); }
        },
        "view" | "vnc" => {
            if running().is_none() { start_detached(); }
            let url = format!("vnc://127.0.0.1:{VNC_PORT}");
            let _ = Command::new("virt-viewer").arg(&url).arg("--wait").status();
        }
        "rdp" => {
            if running().is_none() { start_detached(); }
            let addr = format!("/v:127.0.0.1:{RDP_PORT}");
            let st = Command::new("xfreerdp").arg(&addr).arg("+clipboard").arg("/dynamic-resolution").status();
            if st.is_err() {
                println!("xfreerdp 未装。请用 Remmina 新建 RDP: 127.0.0.1:{RDP_PORT} (剪贴板已共享), 或 winvm view 走 VNC");
            }
        }
        "suspend" | "pause" => match running() { Some(p) => { sig(p, "STOP"); println!("已挂起 (pid {p})"); } None => println!("未在运行") },
        "resume" => match running() { Some(p) => { sig(p, "CONT"); println!("已恢复 (pid {p})"); } None => println!("未在运行") },
        "down" | "stop" => match running() { Some(p) => { sig(p, "TERM"); println!("已结束 (pid {p})"); } None => println!("未在运行") },
        "status" => match running() { Some(p) => println!("running (pid {p})"), None => println!("stopped") },
        _ => help(),
    }
}
