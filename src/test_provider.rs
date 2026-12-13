//! The two link-time hooks `provider.rs` declares, defined for this crate's
//! own tests. In a C library they come from the crate the ABI is linked into
//! (rsemu's are over its full catalog); here they compose the families the
//! tests name boards of: the Apple 1, the NES and the PC.

use alloc::string::String;
use std::sync::OnceLock;

use rsemu_core::machine::Catalog;

static CATALOG: OnceLock<Catalog> = OnceLock::new();

// SAFETY: the symbol is the one `provider.rs` declares, with the same
// signature; nothing else in the test binary defines it.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
fn __rsemu_ffi_catalog() -> rsemu_core::Result<&'static Catalog> {
    if let Some(catalog) = CATALOG.get() {
        return Ok(catalog);
    }
    let mut catalog = Catalog::new();
    rsemu_dev_apple::register(&mut catalog)?;
    rsemu_dev_nes::register(&mut catalog)?;
    rsemu_dev_pc::register(&mut catalog)?;
    Ok(CATALOG.get_or_init(|| catalog))
}

// SAFETY: as above.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
fn __rsemu_ffi_build_info() -> String {
    alloc::format!(
        "rsemu {} (rsemu-ffi test provider)",
        env!("CARGO_PKG_VERSION")
    )
}
