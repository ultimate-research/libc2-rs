use core::ffi::c_void;

use crate::{app::StageGroundCliff, cpp};

#[repr(C)]
pub struct StageGroundEdgeCollection {
    pub edge: cpp::Vector<*mut c_void>, // app::GroundCollisionEdge
    pub cliff: cpp::Vector<cpp::UniquePtr<StageGroundCliff>>,
}

#[cfg(test)]
#[rustfmt::skip]
mod tests {
    #[test]
    fn assert_mem() {
        use super::*;
        use core::mem::offset_of;

        assert_eq!(size_of::<StageGroundEdgeCollection>(), 0x30);
        assert_eq!(offset_of!(StageGroundEdgeCollection, edge), 0x0);
        assert_eq!(offset_of!(StageGroundEdgeCollection, cliff), 0x18);
    }
}
