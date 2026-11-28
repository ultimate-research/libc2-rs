use core::ffi::c_void;

use crate::{
    app::{ItemKind, StageBase, StageDrawModel, StageSimpleTimer},
    cpp,
    phx::Vector3f,
};

#[repr(C)]
pub struct StageKumiteItemBaseController {
    pub status: StageKumiteItemBaseControllerStatus,
    pub stage_base: *const StageBase,
    pub kumite_itembase: [cpp::UniquePtr<StageKumiteItemBase>; Self::KUMITE_ITEMBASE_NUM],
    pub item_kind: ItemKind,
    pub item_variation: i32,
    pub move_dir: StageKumiteItemBaseMoveDir,
    pub move_param: [StageKumiteItemBaseMoveParam; Self::KUMITE_ITEMBASE_NUM],
    pub move_speed: f32,
}

impl StageKumiteItemBaseController {
    /// The number of floating platforms.
    const KUMITE_ITEMBASE_NUM: usize = 2;
}

#[cfg(feature = "impl")]
impl StageKumiteItemBaseController {
    /// Creates a new `StageKumiteItemBaseController`.
    pub fn new(stage_base: *const StageBase) -> Self {
        let mut this = core::mem::MaybeUninit::<Self>::uninit();

        // SAFETY: The C++ constructor will initialize the object for us.
        unsafe {
            this.assume_init_mut().construct(stage_base);
            this.assume_init()
        }
    }

    /// Creates a new `StageKumiteItemBaseController` in place.
    fn construct(&mut self, stage_base: *const StageBase) {
        #[skyline::from_offset(0x25F5AD0)]
        fn inner(this: *mut StageKumiteItemBaseController, stage_base: *const StageBase);

        unsafe {
            inner(self, stage_base);
        }
    }

    /// Updates the state of this `StageKumiteItemBaseController`.
    pub fn update(&mut self, step_frame: f32) {
        #[skyline::from_offset(0x25F6200)]
        fn inner(this: *mut StageKumiteItemBaseController, step_frame: f32);

        unsafe {
            inner(self, step_frame);
        }
    }
}

#[cfg(feature = "impl")]
impl Drop for StageKumiteItemBaseController {
    fn drop(&mut self) {
        #[skyline::from_offset(0x25F60E0)]
        fn inner(this: *mut StageKumiteItemBaseController);

        unsafe {
            inner(self);
        }
    }
}

#[repr(C)]
pub struct StageKumiteItemBaseMoveParam {
    pub start_pos: Vector3f,
    pub end_pos: Vector3f,
}

#[derive(Debug)]
#[repr(C)]
pub enum StageKumiteItemBaseControllerStatus {
    None,
    Update,
    Disable,
}

#[derive(Debug)]
#[repr(C)]
pub enum StageKumiteItemBaseMoveDir {
    None,
    Right,
    Left,
}

#[repr(C)]
pub struct StageKumiteItemBase {
    pub status: StageKumiteItemBaseStatus,
    pub move_timer: StageSimpleTimer,
    pub camera_subject_wait_timer: StageSimpleTimer,
    pub start_pos: Vector3f,
    pub end_pos: Vector3f,
    pub pos: Vector3f,
    pub draw_model: *mut StageDrawModel,
    pub ground_edge: *mut c_void,
    pub camera_subject: *mut c_void,
}

#[derive(Debug)]
#[repr(C)]
pub enum StageKumiteItemBaseStatus {
    None,
    MoveA,
    MoveB,
    MoveC,
}

#[cfg(test)]
#[rustfmt::skip]
mod tests {
    #[test]
    fn assert_mem() {
        use super::*;
        use core::mem::offset_of;

        assert_eq!(size_of::<StageKumiteItemBaseController>(), 0x80);
        assert_eq!(offset_of!(StageKumiteItemBaseController, status), 0x0);
        assert_eq!(offset_of!(StageKumiteItemBaseController, stage_base), 0x8);
        assert_eq!(offset_of!(StageKumiteItemBaseController, kumite_itembase), 0x10);
        assert_eq!(offset_of!(StageKumiteItemBaseController, item_kind), 0x20);
        assert_eq!(offset_of!(StageKumiteItemBaseController, item_variation), 0x24);
        assert_eq!(offset_of!(StageKumiteItemBaseController, move_dir), 0x28);
        assert_eq!(offset_of!(StageKumiteItemBaseController, move_param), 0x30);
        assert_eq!(offset_of!(StageKumiteItemBaseController, move_speed), 0x70);

        assert_eq!(size_of::<StageKumiteItemBase>(), 0x70);
        assert_eq!(offset_of!(StageKumiteItemBase, status), 0x0);
        assert_eq!(offset_of!(StageKumiteItemBase, move_timer), 0x4);
        assert_eq!(offset_of!(StageKumiteItemBase, camera_subject_wait_timer), 0x10);
        assert_eq!(offset_of!(StageKumiteItemBase, start_pos), 0x20);
        assert_eq!(offset_of!(StageKumiteItemBase, end_pos), 0x30);
        assert_eq!(offset_of!(StageKumiteItemBase, pos), 0x40);
        assert_eq!(offset_of!(StageKumiteItemBase, draw_model), 0x50);
        assert_eq!(offset_of!(StageKumiteItemBase, ground_edge), 0x58);
        assert_eq!(offset_of!(StageKumiteItemBase, camera_subject), 0x60);
    }
}
