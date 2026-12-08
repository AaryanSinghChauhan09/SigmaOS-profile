#![forbid(unsafe_code)]
//! SigmaOS-profile — system profiler CLI.
//!
//! Commands:
//!   collect            full SystemProfile (os/kernel/cpu/mem/disk/uptime)
//!   os | kernel | cpu | memory | disk | uptime   single sections
//!   summary            same as collect, summary() format
//!   json               profile as JSON lines

use sigmaos_profile::SystemProfiler;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() != 1 {
        eprintln!("usage: profile collect|summary|json|os|kernel|cpu|memory|disk|uptime");
        return ExitCode::from(2);
    }
    let fail = |e: String| {
        eprintln!("error: {e}");
        ExitCode::FAILURE
    };
    let mut p = SystemProfiler::new();
    match args[0].as_str() {
        "collect" | "summary" => match p.collect_profile() {
            Ok(prof) => {
                println!("{}", prof.summary());
                ExitCode::SUCCESS
            }
            Err(e) => fail(e.to_string()),
        },
        "json" => match p.collect_profile() {
            Ok(prof) => {
                println!("os_name={:?}", prof.os_name);
                println!("kernel_version={:?}", prof.kernel_version);
                println!("cpu_model={:?}", prof.cpu_model);
                println!("cpu_cores={}", prof.cpu_cores);
                println!("total_memory_mb={}", prof.total_memory_mb);
                println!("available_memory_mb={}", prof.available_memory_mb);
                println!("disk_total_gb={}", prof.disk_total_gb);
                println!("disk_used_gb={}", prof.disk_used_gb);
                println!("uptime_seconds={}", prof.uptime_seconds);
                ExitCode::SUCCESS
            }
            Err(e) => fail(e.to_string()),
        },
        "os" => match p.get_os_name() {
            Ok(v) => {
                println!("{v}");
                ExitCode::SUCCESS
            }
            Err(e) => fail(e.to_string()),
        },
        "kernel" => match p.get_kernel_version() {
            Ok(v) => {
                println!("{v}");
                ExitCode::SUCCESS
            }
            Err(e) => fail(e.to_string()),
        },
        "cpu" => match p.get_cpu_info() {
            Ok((model, cores)) => {
                println!("{model} ({cores} cores)");
                ExitCode::SUCCESS
            }
            Err(e) => fail(e.to_string()),
        },
        "memory" => match p.get_memory_info() {
            Ok((total, avail)) => {
                println!("total={}MB available={}MB", total, avail);
                ExitCode::SUCCESS
            }
            Err(e) => fail(e.to_string()),
        },
        "disk" => match p.get_disk_info() {
            Ok((total, used)) => {
                println!(
                    "total={}GB used={}GB avail={}GB",
                    total / (1024 * 1024 * 1024),
                    used / (1024 * 1024 * 1024),
                    (total - used) / (1024 * 1024 * 1024)
                );
                ExitCode::SUCCESS
            }
            Err(e) => fail(e.to_string()),
        },
        "uptime" => match p.get_uptime() {
            Ok(s) => {
                println!("{s}");
                ExitCode::SUCCESS
            }
            Err(e) => fail(e.to_string()),
        },
        _ => {
            eprintln!("unknown command: {}", args[0]);
            ExitCode::from(2)
        }
    }
}
