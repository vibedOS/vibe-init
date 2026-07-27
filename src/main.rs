// SPDX-License-Identifier: MIT

#![no_main]
#![no_std]

use core::ffi::{CStr, c_char};
use core::panic::PanicInfo;
use core::ptr;
use vibe_rt::{Args, Env, Fork, entry, eprintln, execve, fork, mount, sleep, wait_pid};

entry!(main);

fn main(_args: Args<'_>, _env: Env<'_>) -> i32 {
    vibe_rt::println!("vibe-init: starting");
    mount_filesystem(b"devtmpfs\0", b"/dev\0", b"devtmpfs\0");
    mount_filesystem(b"proc\0", b"/proc\0", b"proc\0");
    mount_filesystem(b"sysfs\0", b"/sys\0", b"sysfs\0");
    vibe_rt::println!("vibeOS ready");

    loop {
        supervise_shell();
    }
}

fn supervise_shell() {
    match fork() {
        Ok(Fork::Child) => run_shell(),
        Ok(Fork::Parent(pid)) => {
            if let Err(error) = wait_pid(pid) {
                eprintln!("vibe-init: wait failed: errno {}", error.0);
            }
            sleep(1);
        }
        Err(error) => {
            eprintln!("vibe-init: fork failed: errno {}", error.0);
            sleep(1);
        }
    }
}

fn run_shell() -> ! {
    let path = c_string(b"/bin/vibe-sh\0");
    let arguments = [path.as_ptr(), ptr::null::<c_char>()];
    let environment = [ptr::null::<c_char>()];

    // SAFETY: Both pointer arrays are null-terminated and reference static C strings.
    if let Err(error) = unsafe { execve(path, arguments.as_ptr(), environment.as_ptr()) } {
        eprintln!("vibe-init: exec shell failed: errno {}", error.0);
    }
    vibe_rt::exit(127)
}

fn mount_filesystem(source: &'static [u8], target: &'static [u8], filesystem: &'static [u8]) {
    let source = c_string(source);
    let target = c_string(target);
    let filesystem = c_string(filesystem);

    if let Err(error) = mount(Some(source), target, filesystem, 0, None) {
        eprintln!(
            "vibe-init: failed to mount {}: errno {}",
            target.to_str().unwrap_or("<invalid>"),
            error.0
        );
    }
}

fn c_string(bytes: &'static [u8]) -> &'static CStr {
    CStr::from_bytes_with_nul(bytes).expect("static C string")
}

#[panic_handler]
fn panic(info: &PanicInfo<'_>) -> ! {
    eprintln!("vibe-init panic: {info}");
    vibe_rt::exit(101)
}
