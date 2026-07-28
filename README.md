# vibe-init

The Rust PID 1 for vibeOS.

It mounts devtmpfs, procfs, sysfs, and the persistent `/var/www` volume, then
launches and supervises `vibe-sh` and `vibe-httpd`.
