# rsemu-ffi

[![CI](https://github.com/rsemu/rsemu-ffi/actions/workflows/ci.yml/badge.svg)](https://github.com/rsemu/rsemu-ffi/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/rsemu-ffi.svg)](https://crates.io/crates/rsemu-ffi)
[![docs.rs](https://img.shields.io/docsrs/rsemu-ffi)](https://docs.rs/rsemu-ffi)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

C ABI for the rsemu emulator over a caller-provided machine catalog.

Part of [rsemu](https://github.com/rsemu/rsemu), a multiplatform emulator in
pure Rust built bottom-up on a generic framework. rsemu is split into one
crate per family (CPU cores, device families, buses, host frontends), each in
its own repository under [github.com/rsemu](https://github.com/rsemu), so a
program can depend on exactly the parts it runs. `rsemu` itself is the CLI and
browser frontend over all of them.

## Using it

```toml
[dependencies]
rsemu-core = "0.2"
rsemu-ffi = "0.2"
```

The final Rust program or library supplies two Rust ABI symbols for the
C API. Define them once. This minimal provider exposes the built-in
classes and an empty board list.

```rust
use rsemu_core::machine::Catalog;
use std::sync::OnceLock;

#[unsafe(no_mangle)]
fn __rsemu_ffi_catalog() -> rsemu_core::Result<&'static Catalog> {
    static CATALOG: OnceLock<Catalog> = OnceLock::new();
    Ok(CATALOG.get_or_init(Catalog::new))
}

#[unsafe(no_mangle)]
fn __rsemu_ffi_build_info() -> String {
    format!("my-emulator {}", env!("CARGO_PKG_VERSION"))
}

fn main() {
    assert_eq!(rsemu_ffi::rsemu_catalog_count(), 0);
}
```

Register any board families before publishing the catalog. See the
[full provider](https://github.com/rsemu/rsemu/blob/master/src/ffi/compose.rs)
for an example that handles registration errors. The default `ffi`
feature enables `std`. Use `rsemu_ffi::header::generate()` for the C header.

## Scheduling and checkpoints

Use `rsemu_machine_run_ns(vm, duration)` for a relative advance.
Use `rsemu_machine_run_until_ns(vm, deadline)` for an absolute guest time.
For example, running to 1,000,000 ns, saving, restoring and running to
2,000,000 ns gives the same final clock as one 2 ms run. Each relative
duration rounds down independently, which can leave the last scheduler
round pending. An absolute deadline already reached does nothing.

For exact stops, use `rsemu_machine_time_raw` to read whole seconds
and a fractional word in units of 2⁻⁶⁴ seconds. The two words are the
high and low halves of the monitor's `@count`. Pass them directly to
`rsemu_machine_run_until_raw` on another machine or after a restore.

```c
uint64_t seconds, fraction;
rsemu_status status = rsemu_machine_time_raw(vm, RSEMU_TIME_NOW,
                                             &seconds, &fraction);
if (status == RSEMU_OK) {
    status = rsemu_machine_run_until_raw(peer, seconds, fraction);
}
```

Use `RSEMU_TIME_FRONTIER` for the end of the last completed round,
`RSEMU_TIME_DEFERRED` for the gap between that frontier and the clock,
and `RSEMU_TIME_QUANTUM` for the configured round length. Each call
reads one value. Keep the machine stopped while comparing them.

Call `rsemu_machine_save` with zero capacity to obtain the required
length. Keep the machine stopped between that call and the write.
A short buffer is left untouched and the required length is reported.
Loading a snapshot temporarily holds a backup of the current state in
case a device rejects its data. Check the return code and use
`rsemu_last_error` to detect a failed recovery.

## Device diagnostics

`rsemu_machine_diagnostics(machine, out, &len)` writes UTF-8 lines such
as `dram.dirty_pages=1`. Use the same two-call buffer convention as
`rsemu_machine_save`. Pass a null buffer and zero length to learn how
many bytes are needed. A nonempty sample reports `RSEMU_BUFFER_TOO_SMALL`.
Keep the machine stopped until the second call, or resize and retry
if the counters have grown. Use the returned length when reading the
text. There is no final NUL byte.

Use `rsemu_machine_diagnostic(machine, "dram", "dirty_pages", out, &len)`
to sample only the named device. This returns just the UTF-8 value,
such as `1`, using the same buffer convention. The value is unescaped,
so escape control characters before printing it to a terminal. An
unknown device or field returns `RSEMU_INVALID_INPUT`.

## Developing

Clone [rsemu-dev](https://github.com/rsemu/rsemu-dev) and run these commands
from its root.

```sh
./clone-all.sh
cd crates/rsemu-ffi
cargo test --all-features
```

The script checks out the crates side by side and writes
`crates/.cargo/config.toml`. Run Cargo inside the crate directory to use
the local dependencies. Each checkout has its own Git history.

See [the project guidelines](https://github.com/rsemu/rsemu/blob/master/CLAUDE.md)
for design rules, source provenance and commit conventions.

## License

MIT. See [LICENSE](LICENSE).
