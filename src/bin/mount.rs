#![forbid(unsafe_code)]
//! Mount utility for SigmaOS.
//!
//! Mounts/unmounts filesystems via the kernel VFS syscalls, or lists
//! the mount table when invoked without arguments.

#![no_std]
#![no_main]
#![allow(dead_code, static_mut_refs)]

extern crate alloc;
extern crate sigma_sys;

use alloc::string::String;
use alloc::vec::Vec;
use core::alloc::{GlobalAlloc, Layout};
use sigma_sys::{exit, mount, mountlist, print, umount};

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
    let _ = print("mount: panic\n");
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

fn fs_kind_name(kind: u64) -> &'static str {
    match kind {
        1 => "initramfs",
        2 => "fat32",
        _ => "other",
    }
}

fn list_mounts() -> i32 {
    match mountlist() {
        Ok(mounts) => {
            let _ = print("KIND       PATH\n");
            for m in &mounts {
                let line = alloc::format!("{:<10} {}\n", fs_kind_name(m.kind), m.path);
                let _ = print(&line);
            }
            if mounts.is_empty() {
                let _ = print("mount: no filesystems mounted\n");
            }
            0
        }
        Err(e) => {
            let _ = print("mount: list failed: ");
            let _ = print(&alloc::format!("{}", e));
            let _ = print("\n");
            1
        }
    }
}

fn main_inner(argc: u64, argv: *const *const u8) -> ! {
    let args = collect_args(argc, argv);
    let rc = match args.get(1).map(String::as_str) {
        None => list_mounts(),
        Some("umount") | Some("-u") => match args.get(2) {
            Some(target) => match umount(target) {
                Ok(()) => {
                    let _ = print("umount: unmounted ");
                    let _ = print(target);
                    let _ = print("\n");
                    0
                }
                Err(e) => {
                    let _ = print("umount: ");
                    let _ = print(&alloc::format!("{}", e));
                    let _ = print("\n");
                    1
                }
            },
            None => {
                let _ = print("usage: mount umount <target>\n");
                2
            }
        },
        _ => {
            // mount [-t fstype] <source> <target>
            let mut fstype = "other";
            let mut positional: Vec<&str> = Vec::new();
            let mut i = 1;
            while i < args.len() {
                if args[i] == "-t" {
                    i += 1;
                    match args.get(i) {
                        Some(t) => fstype = t.as_str(),
                        None => {
                            let _ = print("mount: -t requires a filesystem type\n");
                            exit(2);
                        }
                    }
                } else {
                    positional.push(args[i].as_str());
                }
                i += 1;
            }
            match positional.as_slice() {
                [source, target] => match mount(source, target, fstype) {
                    Ok(()) => {
                        let _ = print("mount: mounted ");
                        let _ = print(source);
                        let _ = print(" at ");
                        let _ = print(target);
                        let _ = print(" (");
                        let _ = print(fstype);
                        let _ = print(")\n");
                        0
                    }
                    Err(e) => {
                        let _ = print("mount: ");
                        let _ = print(&alloc::format!("{}", e));
                        let _ = print("\n");
                        1
                    }
                },
                _ => {
                    let _ = print("usage: mount [-t fstype] <source> <target>\n");
                    let _ = print("       mount            list mounts\n");
                    let _ = print("       mount umount <target>\n");
                    2
                }
            }
        }
    };
    exit(rc);
}
