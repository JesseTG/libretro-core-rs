//! Head-mounted display state.

use crate::raw;

/// The space head-tracked poses are in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum VrReferenceSpace {
    /// Seated: the origin is the head at session start or the last recenter.
    #[default]
    Local,
    /// Standing: the origin is on the floor. `Local` where the runtime has
    /// no stage.
    Stage,
}

impl VrReferenceSpace {
    pub(crate) const fn as_raw(self) -> raw::retro_vr_reference_space {
        match self {
            Self::Local => raw::retro_vr_reference_space::Local,
            Self::Stage => raw::retro_vr_reference_space::Stage,
        }
    }
}
