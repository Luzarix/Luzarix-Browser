//! `folders`: the folders the profiles are kept in. A profile names its folder itself (`meta.folder`); this group keeps
//! the folders that are empty too, and changes one for all of its profiles.

pub mod create;
pub mod delete;
pub mod info;
pub mod list;
pub mod rename;
pub mod set_color;

use lb_rpc::CatalogEntry;

/// Methods of the group, in the order of `docs/reference/api.md`.
pub const METHODS: &[CatalogEntry] = &[
    CatalogEntry::method::<list::FoldersList>(),
    CatalogEntry::method::<create::FoldersCreate>(),
    CatalogEntry::method::<rename::FoldersRename>(),
    CatalogEntry::method::<set_color::FoldersSetColor>(),
    CatalogEntry::method::<delete::FoldersDelete>(),
];
