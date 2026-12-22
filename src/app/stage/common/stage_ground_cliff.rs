use core::ffi::c_void;

use crate::{app::grcol::AttributeFlags, lib::FixedBaseString64};

#[repr(C)]
pub struct StageGroundCliff {
    pub edge: *mut c_void, // app::GroundCollisionEdge
    pub line: *mut c_void, // app::GroundCollisionLine
    pub line_index: u32,
    pub ty: AttributeFlags,
    pub name: FixedBaseString64,
}
/*
#[cfg(feature = "impl")]
impl StageGroundCliff {
    pub fn enable(&mut self) {
        unsafe {
            (*(*self.line).cliff).is_valid = true;
        }
    }

    pub fn disable(&mut self) {
        unsafe {
            (*(*self.line).cliff).is_valid = false;
        }
    }
}
*/
#[cfg(test)]
#[rustfmt::skip]
mod tests {
    #[test]
    fn assert_mem() {
        use super::*;
        use core::mem::offset_of;

        assert_eq!(size_of::<StageGroundCliff>(), 0x60);
        assert_eq!(offset_of!(StageGroundCliff, edge), 0x0);
        assert_eq!(offset_of!(StageGroundCliff, line), 0x8);
        assert_eq!(offset_of!(StageGroundCliff, line_index), 0x10);
        assert_eq!(offset_of!(StageGroundCliff, ty), 0x14);
        assert_eq!(offset_of!(StageGroundCliff, name), 0x18);
    }
}
