use std::{error::Error, fmt::Display};
use wayland_client::{ConnectError, DispatchError, globals::GlobalError};

// Error struct
#[derive(Debug)]
pub enum WaylandError {
    Connect(ConnectError),
    Global(GlobalError),
    Dispatch(DispatchError),
}

impl Display for WaylandError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Connect(err) => write!(
                f,
                "Wayland backend failed to connect to a compositor: {err}"
            ),
            Self::Global(err) => write!(f, "Wayland backend failed while loading globals: {err}"),
            Self::Dispatch(err) => write!(f, "Wayland backend failed dispatch: {err}"),
        }
    }
}

impl Error for WaylandError {}

impl From<ConnectError> for WaylandError {
    fn from(value: ConnectError) -> Self {
        Self::Connect(value)
    }
}

impl From<GlobalError> for WaylandError {
    fn from(value: GlobalError) -> Self {
        Self::Global(value)
    }
}

impl From<DispatchError> for WaylandError {
    fn from(value: DispatchError) -> Self {
        Self::Dispatch(value)
    }
}
