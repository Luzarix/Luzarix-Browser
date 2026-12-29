//! `pages`: tabs of a running profile.

pub mod activate;
pub mod back;
pub mod close;
pub mod forward;
pub mod info;
pub mod list;
pub mod navigate;
pub mod navigation;
pub mod open;
pub mod pdf;
pub mod reload;
pub mod resize;
pub mod screenshot;

use lb_rpc::CatalogEntry;

/// Methods of the group, in the order of `docs/reference/api.md`.
pub const METHODS: &[CatalogEntry] = &[
    CatalogEntry::method::<list::PagesList>(),
    CatalogEntry::method::<open::PagesOpen>(),
    CatalogEntry::method::<close::PagesClose>(),
    CatalogEntry::method::<activate::PagesActivate>(),
    CatalogEntry::method::<navigate::PagesNavigate>(),
    CatalogEntry::method::<reload::PagesReload>(),
    CatalogEntry::method::<back::PagesBack>(),
    CatalogEntry::method::<forward::PagesForward>(),
    CatalogEntry::method::<resize::PagesResize>(),
    CatalogEntry::method::<screenshot::PagesScreenshot>(),
    CatalogEntry::method::<pdf::PagesPdf>(),
];
