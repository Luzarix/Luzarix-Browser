//! `input`: native input events for a page.

pub mod drag;
pub mod key;
pub mod mouse;
pub mod move_to;
pub mod schedule;
pub mod text;
pub mod touch;
pub mod wheel;

use lb_rpc::CatalogEntry;

/// Methods of the group, in the order of `docs/reference/api.md`.
pub const METHODS: &[CatalogEntry] = &[
    CatalogEntry::method::<mouse::InputMouse>(),
    CatalogEntry::method::<key::InputKey>(),
    CatalogEntry::method::<text::InputText>(),
    CatalogEntry::method::<wheel::InputWheel>(),
    CatalogEntry::method::<touch::InputTouch>(),
    CatalogEntry::method::<move_to::InputMoveTo>(),
    CatalogEntry::method::<schedule::InputSchedule>(),
    CatalogEntry::method::<drag::InputDrag>(),
];
