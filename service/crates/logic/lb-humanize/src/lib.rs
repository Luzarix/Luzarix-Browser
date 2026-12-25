//! Natural input (plan §8): what the API asks — move here, click, type this, scroll that far — becomes the timed
//! events a person would produce, as an `input.schedule` the engine plays itself.
//!
//! - [`pointer`]: paths with a bell-shaped speed (minimum jerk), a slight curve (Bézier), the duration of Fitts' law,
//!   an overshoot with its correction on long moves;
//! - [`keyboard`]: key hold and flight times of real typists, slower word starts, optional typos with corrections;
//! - [`ime`]: Chinese, Japanese and Korean text through the input methods of Windows;
//! - [`scroll`]: wheel notches of a mouse, or the pixel deltas and inertia of a trackpad;
//! - [`schedule`]: the actions in order, as `ScheduledEvent`s; a drag rests over its target before the release, and a hand
//!   that waited moves a little before it presses.
//!
//! Every draw comes from a seed ([`noise`]): the same seed and the same actions give the same schedule. The service
//! draws a new one for every run of a profile. The parameters live in [`preset`]: the profile's `behavior.input` and
//! the habits of its person.

#![forbid(unsafe_code)]

mod drag;
pub mod geometry;
pub mod ime;
pub mod keyboard;
pub mod noise;
pub mod pointer;
pub mod preset;
mod press;
pub mod schedule;
pub mod scroll;
mod typing;

pub use geometry::Point;
pub use preset::Preset;
pub use schedule::Schedule;
pub use scroll::ScrollDevice;
