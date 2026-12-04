//! Local endpoints open to the current user only: named pipes on Windows (remote clients rejected), Unix sockets with
//! mode 0600 on macOS (Verified on macOS: no). Streams are tokio streams.

#[cfg(windows)]
mod client;
#[cfg(windows)]
mod security;
#[cfg(windows)]
mod server;
#[cfg(not(windows))]
mod unix;

#[cfg(windows)]
pub use client::{ClientStream, connect};
#[cfg(windows)]
pub use security::{current_user_sid, describe_access};
#[cfg(windows)]
pub use server::{PipeServer, ServerStream};
#[cfg(not(windows))]
pub use unix::{ClientStream, PipeServer, ServerStream, connect, current_user_sid};
