# vibe-init

The Rust PID 1 for vibeOS.

It mounts devtmpfs, procfs, and sysfs, then launches and supervises `vibe-sh`
on the serial console.
