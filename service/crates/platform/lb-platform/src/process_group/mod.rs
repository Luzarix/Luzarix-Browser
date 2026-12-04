//! A group of processes that ends with its owner: a job object with "kill on close" on Windows, a process group
//! killed on drop on macOS (Verified on macOS: no). No engine process outlives the service.

#[cfg(windows)]
mod job_object;
#[cfg(not(windows))]
mod posix_group;

#[cfg(windows)]
pub use job_object::ProcessGroup;
#[cfg(not(windows))]
pub use posix_group::ProcessGroup;
