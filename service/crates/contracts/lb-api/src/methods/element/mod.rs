//! `element`: actions on an element, through native input.

pub mod click;
pub mod focus;
pub mod hover;
pub mod screenshot;
pub mod scroll_into_view;
pub mod select;
pub mod type_text;
pub mod upload;

use lb_rpc::CatalogEntry;

/// Methods of the group, in the order of `docs/reference/api.md`.
pub const METHODS: &[CatalogEntry] = &[
    CatalogEntry::method::<click::ElementClick>(),
    CatalogEntry::method::<type_text::ElementType>(),
    CatalogEntry::method::<select::ElementSelect>(),
    CatalogEntry::method::<hover::ElementHover>(),
    CatalogEntry::method::<focus::ElementFocus>(),
    CatalogEntry::method::<scroll_into_view::ElementScrollIntoView>(),
    CatalogEntry::method::<upload::ElementUpload>(),
    CatalogEntry::method::<screenshot::ElementScreenshot>(),
];
