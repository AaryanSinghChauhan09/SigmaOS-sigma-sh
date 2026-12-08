#![forbid(unsafe_code)]
//! ls utility for SigmaOS.
//!
//! Lists directory contents via the listdir syscall.

#![no_std]
#![no_main]
#![allow(static_mut_refs)]

extern crate alloc;
extern crate sigma_sys;

use alloc::string::String;
use alloc::vec::Vec;
use core::alloc::{GlobalAlloc, Layout};
use sigma_sys::{exit, listdir, print};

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
    let _ = print("ls: panic\n");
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

fn ls_dir(path: &str) -> i32 {
    let mut buf = [0u8; 8192];
    match listdir(path, &mut buf) {
        Ok(n) => {
            let output = String::from_utf8_lossy(&buf[..n]);
            let _ = print(&output);
            0
        }
        Err(_) => {
            let _ = print("ls: failed to list directory\n");
            1
        }
    }
}

fn main_inner(argc: u64, argv: *const *const u8) -> ! {
    let args = collect_args(argc, argv);
    let paths: Vec<&str> = if args.len() > 1 {
        args[1..].iter().map(String::as_str).collect()
    } else {
        alloc::vec!["/"]
    };
    let mut rc = 0;
    for path in paths {
        if ls_dir(path) != 0 {
            rc = 1;
        }
    }
    exit(rc);
}
