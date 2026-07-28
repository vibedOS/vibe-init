# vibe-init

`vibe-init` is the libc-free Rust PID 1 for vibeOS.

## Boot sequence

1. Mount `devtmpfs` at `/dev`.
2. Mount `proc` at `/proc`.
3. Mount `sysfs` at `/sys`.
4. Mount the ext4 `/dev/vdb` volume at `/var/www`.
5. Start `/bin/vibe-sh`.
6. Start `/sbin/vibe-httpd`.
7. Reap children and restart either service when it exits.

Mount and spawn failures are reported to the serial console and retried where
possible. Service definitions are currently compiled in; there is no service
configuration format yet.

## Build

Rust 1.94.0 is selected by `rust-toolchain.toml`.

```sh
cargo build --release
```

The result is
`target/x86_64-unknown-linux-gnu/release/vibe-init`. It is designed to run as
PID 1 through the kernel command line:

```text
rdinit=/sbin/vibe-init
```

The release binary is statically linked and does not use libc.

## License

MIT
