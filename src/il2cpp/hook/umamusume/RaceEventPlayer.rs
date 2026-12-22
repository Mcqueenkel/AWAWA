use crate::{core::{game::Region, Hachimi}, il2cpp::{
    api::il2cpp_class_is_assignable_from,
    ext::Il2CppObjectExt,
    symbols::get_method_addr,
    types::*
}};

static mut CLASS: *mut Il2CppClass = 0 as _;
pub fn class() -> *mut Il2CppClass {
    unsafe { CLASS }
}

pub fn is_event_player(obj: *mut Il2CppObject) -> bool {
    if class().is_null() || obj.is_null() {
        return false;
    }

    let obj_class = unsafe { (*obj).klass() };
    !obj_class.is_null() && il2cpp_class_is_assignable_from(class(), obj_class)
}

def_method_wrapper_fn!(ChangeLastEventIndexByTime, CHANGE_LAST_EVENT_INDEX_BY_TIME_ADDR, (), this: *mut Il2CppObject, time: f32);
static mut GET_SKILL_EVENT_PARAM_ADDR: usize = 0;
static mut GET_SKILL_EVENT_PARAM_ARGC: i32 = 0;
// GL's overload has 7 params: no callerSkillId / abilityValueStatus / abilityTimeStatus (left untouched there).
pub fn GetSkillEventParam(
    sim_ev_data: *mut Il2CppObject,
    horse_idx: *mut i32,
    skill_id: *mut i32,
    detail_index: *mut i32,
    time_int: *mut i32,
    target_flags: *mut i32,
    caller_skill_id: *mut i32,
    activate_type: *mut i32,
    ability_value_status: *mut i32,
    ability_time_status: *mut i32
) {
    unsafe {
        if GET_SKILL_EVENT_PARAM_ADDR == 0 { return; }
        if GET_SKILL_EVENT_PARAM_ARGC == 7 {
            let orig_fn: extern "C" fn(*mut Il2CppObject, *mut i32, *mut i32, *mut i32, *mut i32, *mut i32, *mut i32) =
                std::mem::transmute(GET_SKILL_EVENT_PARAM_ADDR);
            orig_fn(sim_ev_data, horse_idx, skill_id, detail_index, time_int, target_flags, activate_type);
        }
        else {
            let orig_fn: extern "C" fn(*mut Il2CppObject, *mut i32, *mut i32, *mut i32, *mut i32, *mut i32, *mut i32, *mut i32, *mut i32, *mut i32) =
                std::mem::transmute(GET_SKILL_EVENT_PARAM_ADDR);
            orig_fn(sim_ev_data, horse_idx, skill_id, detail_index, time_int, target_flags, caller_skill_id, activate_type, ability_value_status, ability_time_status);
        }
    }
}

pub fn init(umamusume: *const Il2CppImage) {
    get_class_or_return!(umamusume, Gallop, RaceEventPlayer);

    unsafe {
        CLASS = RaceEventPlayer;
        CHANGE_LAST_EVENT_INDEX_BY_TIME_ADDR = get_method_addr(RaceEventPlayer, c"ChangeLastEventIndexByTime", 1);
        GET_SKILL_EVENT_PARAM_ARGC = if Hachimi::instance().game.region == Region::Global { 7 } else { 10 };
        GET_SKILL_EVENT_PARAM_ADDR = get_method_addr(RaceEventPlayer, c"GetSkillEventParam", GET_SKILL_EVENT_PARAM_ARGC);
    }
}
