#![forbid(unsafe_code)]
//! cat utility for SigmaOS.
//!
//! Reads and prints file contents via the read/open syscalls.

#![no_std]
#![no_main]
#![allow(static_mut_refs)]

extern crate alloc;
extern crate sigma_sys;

use alloc::string::String;
use alloc::vec::Vec;
use core::alloc::{GlobalAlloc, Layout};
use sigma_sys::{close, exit, open, print, read};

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
    let _ = print("cat: panic\n");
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

fn cat_file(path: &str) -> i32 {
    match open(path, 0) {
        Ok(fd) => {
            let mut buf = [0u8; 4096];
            loop {
                match read(fd, &mut buf) {
                    Ok(0) => break,
                    Ok(n) => {
                        let _ = print(String::from_utf8_lossy(&buf[..n]).as_ref());
                    }
                    Err(_) => {
                        let _ = print("cat: read error\n");
                        let _ = close(fd);
                        return 1;
                    }
                }
            }
            let _ = close(fd);
            0
        }
        Err(_) => {
            let _ = print("cat: failed to open file\n");
            1
        }
    }
}

fn main_inner(argc: u64, argv: *const *const u8) -> ! {
    let args = collect_args(argc, argv);
    if args.len() < 2 {
        let _ = print("usage: cat <file>...\n");
        exit(2);
    }
    let mut rc = 0;
    for path in &args[1..] {
        let r = cat_file(path);
        if r != 0 {
            rc = r;
        }
    }
    exit(rc);
}
