use crate::{
    core::{game::Region, Hachimi},
    windows::free_camera::{self, CameraScene},
    il2cpp::{
        symbols::get_method_addr,
        types::*,
    },
};

static mut GET_PREFAB_ATTACH_TRANSFORM_ADDR: usize = 0;
static mut GET_EYE_L_TRANS_ADDR: usize = 0;
static mut GET_EYE_R_TRANS_ADDR: usize = 0;

// Global has no (part, name) overload; the eye parts (0x7/0x8) come from get_EyeLTrans/get_EyeRTrans there.
pub fn GetPrefabAttachTransform(this: *mut Il2CppObject, part: i32, name: *mut Il2CppString) -> *mut Il2CppObject {
    unsafe {
        if GET_PREFAB_ATTACH_TRANSFORM_ADDR != 0 {
            let orig_fn: extern "C" fn(*mut Il2CppObject, i32, *mut Il2CppString) -> *mut Il2CppObject =
                std::mem::transmute(GET_PREFAB_ATTACH_TRANSFORM_ADDR);
            return orig_fn(this, part, name);
        }
        let addr = match part {
            0x7 => GET_EYE_L_TRANS_ADDR,
            0x8 => GET_EYE_R_TRANS_ADDR,
            _ => 0,
        };
        if addr == 0 {
            return std::ptr::null_mut();
        }
        let getter: extern "C" fn(*mut Il2CppObject) -> *mut Il2CppObject = std::mem::transmute(addr);
        getter(this)
    }
}

pub fn has_prefab_attach_transform() -> bool {
    unsafe { GET_PREFAB_ATTACH_TRANSFORM_ADDR != 0 || (GET_EYE_L_TRANS_ADDR != 0 && GET_EYE_R_TRANS_ADDR != 0) }
}

type RaceUpdateCameraDistanceBlendRateFn = extern "C" fn(
    this: *mut Il2CppObject,
    p1: *mut Il2CppObject,
    p2: *mut Il2CppObject,
    p3: *mut Il2CppObject,
);
extern "C" fn RaceModelController_UpdateCameraDistanceBlendRate(
    this: *mut Il2CppObject,
    p1: *mut Il2CppObject,
    p2: *mut Il2CppObject,
    p3: *mut Il2CppObject,
) {
    if free_camera::is_scene_enabled(CameraScene::Race) {
        return;
    }
    get_orig_fn!(RaceModelController_UpdateCameraDistanceBlendRate, RaceUpdateCameraDistanceBlendRateFn)(
        this,
        p1,
        p2,
        p3,
    );
}

pub fn init(umamusume: *const Il2CppImage) {
    get_class_or_return!(umamusume, "Gallop", RaceModelController);

    let RaceModelController_UpdateCameraDistanceBlendRate_addr =
        get_method_addr(RaceModelController, c"UpdateCameraDistanceBlendRate", 3);
    new_hook!(
        RaceModelController_UpdateCameraDistanceBlendRate_addr,
        RaceModelController_UpdateCameraDistanceBlendRate
    );

    unsafe {
        if Hachimi::instance().game.region == Region::Global {
            GET_EYE_L_TRANS_ADDR = get_method_addr(RaceModelController, c"get_EyeLTrans", 0);
            GET_EYE_R_TRANS_ADDR = get_method_addr(RaceModelController, c"get_EyeRTrans", 0);
        } else {
            GET_PREFAB_ATTACH_TRANSFORM_ADDR =
                get_method_addr(RaceModelController, c"GetPrefabAttachTransform", 2);
        }
    }
}
