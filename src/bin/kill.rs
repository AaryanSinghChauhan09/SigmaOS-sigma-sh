#![forbid(unsafe_code)]
//! kill utility for SigmaOS.
//!
//! Sends signals to processes via the kill syscall.

#![no_std]
#![no_main]
#![allow(static_mut_refs)]

extern crate alloc;
extern crate sigma_sys;

use alloc::string::String;
use alloc::vec::Vec;
use core::alloc::{GlobalAlloc, Layout};
use sigma_sys::{exit, kill, print};

struct Bump;
static mut HEAP: [u8; 16 * 1024] = [0; 16 * 1024];
static mut OFF: usize = 0;

unsafe impl GlobalAlloc for Bump {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        let off = unsafe { OFF };
        let align = l.align().max(16);
        let start = (off + align - 1) & !(align - 1);
        let end = start + l.size();
        if end > HEAP.len() {
            return core::ptr::null_mut();
        }
        unsafe { OFF = end };
        unsafe { HEAP.as_mut_ptr().add(start) }
    }
    unsafe fn dealloc(&self, _p: *mut u8, _l: Layout) {}
}

#[global_allocator]
static ALLOC: Bump = Bump;

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    let _ = print("kill: panic\n");
    exit(101);
}

const SIGTERM: i64 = 15;
const SIGKILL: i64 = 9;

#[unsafe(naked)]
#[no_mangle]
pub extern "C" fn _start() -> ! {
    core::arch::naked_asm!(
        "mov rdi, [rsp]",
        "lea rsi, [rsp + 8]",
        "and rsp, -16",
        "call {main}",
        "ud2",
        main = sym main_inner,
    );
}

fn arg_str(ptr: *const u8) -> String {
    unsafe { core::ffi::CStr::from_ptr(ptr as *const i8) }
        .to_string_lossy()
        .into_owned()
}

fn collect_args(argc: u64, argv: *const *const u8) -> Vec<String> {
    let mut out = Vec::with_capacity(argc as usize);
    for i in 0..argc {
        let p = unsafe { *argv.add(i as usize) };
        if p.is_null() {
            break;
        }
        out.push(arg_str(p));
    }
    out
}

fn signal_number(spec: &str) -> Option<i64> {
    match spec {
        "-TERM" | "-15" | "TERM" => Some(15),
        "-KILL" | "-9" | "KILL" => Some(SIGKILL),
        "-HUP" | "-1" | "HUP" => Some(1),
        "-INT" | "-2" | "INT" => Some(2),
        "-QUIT" | "-3" | "QUIT" => Some(3),
        "-ABRT" | "-6" | "ABRT" => Some(6),
        "-USR1" | "-10" | "USR1" => Some(10),
        "-SEGV" | "-11" | "SEGV" => Some(11),
        "-USR2" | "-12" | "USR2" => Some(12),
        "-PIPE" | "-13" | "PIPE" => Some(13),
        "-ALRM" | "-14" | "ALRM" => Some(14),
        _ => spec.strip_prefix('-').and_then(|s| s.parse::<i64>().ok()),
    }
}

fn main_inner(argc: u64, argv: *const *const u8) -> ! {
    let args = collect_args(argc, argv);
    if args.len() < 2 {
        let _ = print("usage: kill [-signal] <pid>...\n");
        let _ = print("signals: TERM(15) KILL(9) HUP(1) INT(2) or -<number>\n");
        exit(2);
    }

    let mut signal = SIGTERM;
    let mut pids: Vec<i64> = Vec::new();
    let mut i = 1;
    while i < args.len() {
        let a = &args[i];
        if a.starts_with('-') && a.len() > 1 && pids.is_empty() {
            match signal_number(a) {
                Some(s) => signal = s,
                None => {
                    let _ = print("kill: unknown signal: ");
                    let _ = print(a);
                    let _ = print("\n");
                    exit(2);
                }
            }
        } else {
            match a.parse::<i64>() {
                Ok(p) if p > 0 => pids.push(p),
                _ => {
                    let _ = print("kill: invalid pid: ");
                    let _ = print(a);
                    let _ = print("\n");
                    exit(2);
                }
            }
        }
        i += 1;
    }

    if pids.is_empty() {
        let _ = print("kill: no pid specified\n");
        exit(2);
    }

    let mut rc = 0;
    for pid in pids {
        match kill(pid, signal) {
            Ok(()) => {
                let _ = print("kill: sent signal ");
                let _ = print(&alloc::format!("{}", signal));
                let _ = print(" to pid ");
                let _ = print(&alloc::format!("{}", pid));
                let _ = print("\n");
            }
            Err(e) => {
                let _ = print("kill: ");
                let _ = print(&alloc::format!("{}", pid));
                let _ = print(": ");
                let _ = print(&alloc::format!("{}", e));
                let _ = print("\n");
                rc = 1;
            }
        }
    }
    exit(rc);
}
