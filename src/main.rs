// SPDX-License-Identifier: MIT

#![no_main]
#![no_std]

use core::ffi::{CStr, c_char};
use core::panic::PanicInfo;
use core::ptr;
use vibe_rt::{Args, Env, Fork, entry, eprintln, execve, fork, mount, sleep, wait_any};

entry!(main);

fn main(_args: Args<'_>, _env: Env<'_>) -> i32 {
    vibe_rt::println!("vibe-init: starting");
    mount_filesystem(b"devtmpfs\0", b"/dev\0", b"devtmpfs\0");
    mount_filesystem(b"proc\0", b"/proc\0", b"proc\0");
    mount_filesystem(b"sysfs\0", b"/sys\0", b"sysfs\0");
    mount_filesystem(b"/dev/vdb\0", b"/var/www\0", b"ext4\0");
    vibe_rt::println!("vibeOS ready");

    let mut shell = None;
    let mut httpd = None;
    loop {
        if shell.is_none() {
            shell = spawn(b"/bin/vibe-sh\0");
        }
        if httpd.is_none() {
            httpd = spawn(b"/sbin/vibe-httpd\0");
        }
        if shell.is_none() || httpd.is_none() {
            sleep(1);
            continue;
        }

        match wait_any() {
            Ok((pid, _status)) if Some(pid) == shell => shell = None,
            Ok((pid, _status)) if Some(pid) == httpd => httpd = None,
            Ok(_) => {}
            Err(error) => {
                eprintln!("vibe-init: wait failed: errno {}", error.0);
                sleep(1);
            }
        }
    }
}

fn spawn(path: &'static [u8]) -> Option<i32> {
    match fork() {
        Ok(Fork::Child) => run(path),
        Ok(Fork::Parent(pid)) => Some(pid),
        Err(error) => {
            eprintln!("vibe-init: fork failed: errno {}", error.0);
            None
        }
    }
}

fn run(path: &'static [u8]) -> ! {
    let path = c_string(path);
    let arguments = [path.as_ptr(), ptr::null::<c_char>()];
    let environment = [ptr::null::<c_char>()];

    // SAFETY: Both pointer arrays are null-terminated and reference static C strings.
    if let Err(error) = unsafe { execve(path, arguments.as_ptr(), environment.as_ptr()) } {
        eprintln!(
            "vibe-init: exec {} failed: errno {}",
            path.to_str().unwrap_or("<invalid>"),
            error.0
        );
    }
    vibe_rt::exit(127)
}

fn mount_filesystem(source: &'static [u8], target: &'static [u8], filesystem: &'static [u8]) {
    let source = c_string(source);
    let target = c_string(target);
    let filesystem = c_string(filesystem);

    match mount(Some(source), target, filesystem, 0, None) {
        Ok(()) | Err(vibe_rt::Errno(16)) => {}
        Err(error) => {
            eprintln!(
                "vibe-init: failed to mount {}: errno {}",
                target.to_str().unwrap_or("<invalid>"),
                error.0
            );
        }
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
