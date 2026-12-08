#![forbid(unsafe_code)]
//! ps utility for SigmaOS.
//!
//! Lists processes from the kernel process table via procinfo.

#![no_std]
#![no_main]
#![allow(static_mut_refs)]

extern crate alloc;
extern crate sigma_sys;

use core::alloc::{GlobalAlloc, Layout};
use sigma_sys::{exit, getpid, print, procinfo};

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
    let _ = print("ps: panic\n");
    exit(101);
}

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

fn main_inner(_argc: u64, _argv: *const *const u8) -> ! {
    let _ = print("  PID  STATE        EXIT\n");
    let rc = match procinfo() {
        Ok(procs) => {
            let mut shown = 0u32;
            for (pid, flags, code) in procs.iter() {
                if *pid == 0 {
                    continue;
                }
                shown += 1;
                let state = if flags & 1 != 0 {
                    "exited"
                } else if flags & 2 != 0 {
                    "sleeping"
                } else if flags & 4 != 0 {
                    "reaped"
                } else {
                    "running"
                };
                let line = if flags & 1 != 0 {
                    alloc::format!("{:>6}  {:<12} {}\n", pid, state, code)
                } else {
                    alloc::format!("{:>6}  {}\n", pid, state)
                };
                let _ = print(&line);
            }
            if shown == 0 {
                let _ = print("ps: no processes\n");
            }
            0
        }
        Err(_) => {
            // Fall back to reporting just ourselves.
            match getpid() {
                Ok(pid) => {
                    let line = alloc::format!("{:>6}  running\n", pid);
                    let _ = print(&line);
                    0
                }
                Err(_) => {
                    let _ = print("ps: failed to get pid\n");
                    1
                }
            }
        }
    };
    exit(rc);
}
