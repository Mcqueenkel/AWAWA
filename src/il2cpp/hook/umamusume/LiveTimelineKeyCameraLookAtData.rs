use crate::{
    core::free_camera::{self, CameraScene, FreeCameraMode},
    il2cpp::{
        symbols::get_method_addr,
        types::*,
    },
};

use super::LiveTimelineControl;

// JP: static GetCharacterWorldPos(timelineControl, posFlag, charaParts, charaPos, offset,
// isAttachedToProps, propsIndex, propsAttachNodeIndex)
#[cfg(target_os = "windows")]
type GetCharacterWorldPosFn = extern "C" fn(
    ret: *mut Vector3_t,
    timeline_control: *mut Il2CppObject,
    pos_flag: i32,
    chara_parts: i32,
    chara_pos: *mut Vector3_t,
    offset: *mut Vector3_t,
    is_attached_to_props: bool,
    props_index: i32,
    props_attach_node_index: i32,
) -> *mut Vector3_t;

// GL: static GetCharacterWorldPos(timelineControl, posFlag, charaParts, charaPos, offset)
#[cfg(target_os = "windows")]
type GetCharacterWorldPos5Fn = extern "C" fn(
    ret: *mut Vector3_t,
    timeline_control: *mut Il2CppObject,
    pos_flag: i32,
    chara_parts: i32,
    chara_pos: *mut Vector3_t,
    offset: *mut Vector3_t,
) -> *mut Vector3_t;

// Shared body; `orig(pos_flag, chara_parts, reset_props)` calls the trampoline.
#[cfg(target_os = "windows")]
fn hooked_world_pos(
    timeline_control: *mut Il2CppObject,
    mut pos_flag: i32,
    mut chara_parts: i32,
    chara_pos: *mut Vector3_t,
    offset: *mut Vector3_t,
    orig: impl Fn(i32, i32, bool) -> *mut Vector3_t,
) -> *mut Vector3_t {
    free_camera::set_live_active();
    LiveTimelineControl::set_current(timeline_control);

    if free_camera::is_live_secondary_camera_update() {
        return orig(pos_flag, chara_parts, false);
    }

    let is_selfie_stick = free_camera::is_scene_enabled(CameraScene::Live)
        && free_camera::mode() == FreeCameraMode::SelfieStick;
    let is_head_selfie = free_camera::is_live_head_selfie();

    if is_selfie_stick {
        pos_flag = free_camera::live_position_flag();
        chara_parts = free_camera::live_part();
        unsafe {
            if !chara_pos.is_null() {
                *chara_pos = Vector3_t::default();
            }
            if !offset.is_null() {
                *offset = Vector3_t::default();
            }
        }
    }

    let result = orig(pos_flag, chara_parts, is_selfie_stick);

    if is_selfie_stick && !result.is_null() {
        if is_head_selfie {
            free_camera::update_live_head_part_target(unsafe { *result });
        } else {
            free_camera::update_live_follow_position_target(unsafe { *result });
        }
    }
    result
}

#[cfg(target_os = "windows")]
extern "C" fn GetCharacterWorldPos(
    ret: *mut Vector3_t,
    timeline_control: *mut Il2CppObject,
    pos_flag: i32,
    chara_parts: i32,
    chara_pos: *mut Vector3_t,
    offset: *mut Vector3_t,
    is_attached_to_props: bool,
    props_index: i32,
    props_attach_node_index: i32,
) -> *mut Vector3_t {
    hooked_world_pos(timeline_control, pos_flag, chara_parts, chara_pos, offset, |pos_flag, chara_parts, reset_props| {
        let (a, i, n) = if reset_props { (false, 0, 0) } else { (is_attached_to_props, props_index, props_attach_node_index) };
        get_orig_fn!(GetCharacterWorldPos, GetCharacterWorldPosFn)(
            ret, timeline_control, pos_flag, chara_parts, chara_pos, offset, a, i, n,
        )
    })
}

#[cfg(target_os = "windows")]
extern "C" fn GetCharacterWorldPos5(
    ret: *mut Vector3_t,
    timeline_control: *mut Il2CppObject,
    pos_flag: i32,
    chara_parts: i32,
    chara_pos: *mut Vector3_t,
    offset: *mut Vector3_t,
) -> *mut Vector3_t {
    hooked_world_pos(timeline_control, pos_flag, chara_parts, chara_pos, offset, |pos_flag, chara_parts, _| {
        get_orig_fn!(GetCharacterWorldPos5, GetCharacterWorldPos5Fn)(
            ret, timeline_control, pos_flag, chara_parts, chara_pos, offset,
        )
    })
}

#[cfg(target_os = "android")]
type GetCharacterWorldPosFn = extern "C" fn(
    timeline_control: *mut Il2CppObject,
    pos_flag: i32,
    chara_parts: i32,
    chara_pos: Vector3_t,
    offset: Vector3_t,
    is_attached_to_props: bool,
    props_index: i32,
    props_attach_node_index: i32,
) -> Vector3_t;

#[cfg(target_os = "android")]
extern "C" fn GetCharacterWorldPos(
    timeline_control: *mut Il2CppObject,
    mut pos_flag: i32,
    mut chara_parts: i32,
    mut chara_pos: Vector3_t,
    mut offset: Vector3_t,
    mut is_attached_to_props: bool,
    mut props_index: i32,
    mut props_attach_node_index: i32,
) -> Vector3_t {
    free_camera::set_live_active();
    LiveTimelineControl::set_current(timeline_control);

    if free_camera::is_live_secondary_camera_update() {
        return get_orig_fn!(GetCharacterWorldPos, GetCharacterWorldPosFn)(
            timeline_control,
            pos_flag,
            chara_parts,
            chara_pos,
            offset,
            is_attached_to_props,
            props_index,
            props_attach_node_index,
        );
    }

    let is_selfie_stick = free_camera::is_scene_enabled(CameraScene::Live)
        && free_camera::mode() == FreeCameraMode::SelfieStick;
    let is_head_selfie = free_camera::is_live_head_selfie();

    if is_selfie_stick {
        pos_flag = free_camera::live_position_flag();
        chara_parts = free_camera::live_part();
        chara_pos = Vector3_t::default();
        offset = Vector3_t::default();
        is_attached_to_props = false;
        props_index = 0;
        props_attach_node_index = 0;
    }

    let result = get_orig_fn!(GetCharacterWorldPos, GetCharacterWorldPosFn)(
        timeline_control,
        pos_flag,
        chara_parts,
        chara_pos,
        offset,
        is_attached_to_props,
        props_index,
        props_attach_node_index,
    );

    if is_selfie_stick {
        if is_head_selfie {
            free_camera::update_live_head_part_target(result);
        } else {
            free_camera::update_live_follow_position_target(result);
        }
    }
    result
}

pub fn init(umamusume: *const Il2CppImage) {
    get_class_or_return!(umamusume, "Gallop.Live.Cutt", LiveTimelineKeyCameraLookAtData);

    // GL dropped the props params (5 args); JP still has 8.
    #[cfg(target_os = "windows")]
    {
        let GetCharacterWorldPos5_addr = get_method_addr(LiveTimelineKeyCameraLookAtData, c"GetCharacterWorldPos", 5);
        if GetCharacterWorldPos5_addr != 0 {
            new_hook!(GetCharacterWorldPos5_addr, GetCharacterWorldPos5);
            return;
        }
    }

    let GetCharacterWorldPos_addr = get_method_addr(LiveTimelineKeyCameraLookAtData, c"GetCharacterWorldPos", 8);
    new_hook!(GetCharacterWorldPos_addr, GetCharacterWorldPos);
}
