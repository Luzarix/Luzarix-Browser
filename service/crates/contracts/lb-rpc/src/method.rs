//! Methods and events as types.

use schemars::JsonSchema;
use serde::Serialize;
use serde::de::DeserializeOwned;

/// A method of a protocol: its wire name, params and result. Implemented by a marker type per method.
pub trait Method {
    /// Wire name (`profiles.start`).
    const NAME: &'static str;
    /// The `params` member.
    type Params: Serialize + DeserializeOwned + JsonSchema;
    /// The `result` member.
    type Result: Serialize + DeserializeOwned + JsonSchema;
}

/// An event of a protocol: its wire name and payload. Implemented by the payload type.
pub trait Event: Serialize + DeserializeOwned + JsonSchema {
    /// Wire name (`profile.state`).
    const NAME: &'static str;
}

/// Declares the marker type of a method: `method!(ProfilesStart, "profiles.start", Params => Result);`.
#[macro_export]
macro_rules! method {
    ($(#[$meta:meta])* $marker:ident, $name:literal, $params:ty => $result:ty) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
        pub struct $marker;

        impl $crate::Method for $marker {
            const NAME: &'static str = $name;
            type Params = $params;
            type Result = $result;
        }
    };
}

/// Implements [`Event`] for a payload type: `event!(ProfileStateChanged, "profile.state");`.
#[macro_export]
macro_rules! event {
    ($payload:ty, $name:literal) => {
        impl $crate::Event for $payload {
            const NAME: &'static str = $name;
        }
    };
}
