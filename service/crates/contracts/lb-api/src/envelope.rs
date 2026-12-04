//! The envelope of `lba/1`: JSON-RPC 2.0 messages with the API's error object.

use crate::errors::ErrorObject;

/// A response of the service.
pub type Response = lb_rpc::Response<ErrorObject>;

/// Any message on an `lba/1` connection.
pub type Message = lb_rpc::Message<ErrorObject>;

pub use lb_rpc::{Notification, Request};
