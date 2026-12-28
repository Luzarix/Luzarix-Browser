//! `lbt/1` — the page model of Luzarix Browser: what the tracer reports about a page for programs and AI assistants.
//!
//! A [`PageModel`] lists the page's frames (cross-origin ones included) and its nodes in document order, each with a
//! stable reference (`f<frame>:n<node>`), role, accessible name, a subset of attributes, state, geometry, possible
//! actions and selectors. [`ModelDiff`] carries the changes since a revision ([`compare::between`]); [`Query`] finds
//! nodes; [`text_form::format`] renders the compact text form (one line per actionable element), [`reading::format`]
//! the readable text. The JSON Schema `docs/reference/tracer.schema.json` is generated from these types
//! ([`tracer_schema`]).

#![forbid(unsafe_code)]

pub mod compare;
pub mod diff;
pub mod frame;
pub mod geometry;
pub mod node;
pub mod page;
pub mod query;
pub mod reading;
pub mod schema;
pub mod selector;
pub mod text_form;
mod text_state;

pub use diff::ModelDiff;
pub use frame::Frame;
pub use geometry::Rect;
pub use node::{Node, NodeRef};
pub use page::PageModel;
pub use query::Query;
pub use schema::{tracer_schema, tracer_schema_text};

/// Version of the contract that `docs/reference/tracer.md` describes.
pub const CONTRACT_VERSION: &str = "1.0";
