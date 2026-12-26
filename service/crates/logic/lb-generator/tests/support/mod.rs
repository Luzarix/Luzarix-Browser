//! What the tests share.

use lb_catalog::records::Origin;
use lb_catalog::{Catalog, builtin};
use lb_profile_schema::Seed;

/// The seed of the `n`th model.
pub(crate) fn seed(n: u32) -> Seed {
    let mut bytes = [0u8; 32];
    bytes[..4].copy_from_slice(&n.to_le_bytes());
    Seed::from_bytes(bytes)
}

/// The built-in catalogue after the service read a card nobody recorded.
pub(crate) fn with_own(renderer: &str, class: &str, memory_mb: u32) -> Catalog {
    let builtin = builtin::catalog().expect("catalogue");
    let mut set = builtin.gpu_sets.first().expect("a set").clone();
    set.id.0 = "this-computer/own-1a2b3c4d".into();
    set.source.origin = Origin::ThisComputer;
    set.classes = vec![class.into()];
    set.unmasked_renderer = format!("ANGLE ({renderer} Direct3D11 vs_5_0 ps_5_0, D3D11)");
    set.vram_mb = Some(memory_mb);
    let mut catalog = builtin.with_gpu_sets(vec![set.clone()]).expect("catalogue");
    catalog.own = Some(set.reference());
    catalog
}
