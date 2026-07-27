// SPDX-License-Identifier: MIT

#![no_main]
#![no_std]

use core::ffi::CStr;
use core::panic::PanicInfo;
use vibe_rt::{Args, Env, entry, eprintln, mount, pause, println};

entry!(main);

fn main(_args: Args<'_>, _env: Env<'_>) -> i32 {
    println!("vibe-init: starting");
    mount_filesystem(b"devtmpfs\0", b"/dev\0", b"devtmpfs\0");
    mount_filesystem(b"proc\0", b"/proc\0", b"proc\0");
    mount_filesystem(b"sysfs\0", b"/sys\0", b"sysfs\0");
    println!("vibeOS ready");

    loop {
        pause();
    }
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
