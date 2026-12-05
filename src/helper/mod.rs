use super::*;

// Whether glyph exists (using a workaround)
pub unsafe extern "C" fn is_exist_glyph(o_boma: *mut BattleObjectModuleAccessor) -> bool {
    let a_id = WorkModule::get_int64(o_boma, FIGHTER_MARTH_INSTANCE_WORK_ID_INT_GLYPH_ID);
    let is_active = sv_battle_object::is_active(a_id as u32);
    let a_boma = smash::app::sv_battle_object::module_accessor(a_id as u32);
    let is_glyph = StatusModule::status_kind(a_boma) == WEAPON_MARTH_GLYPH_STATUS_KIND_GLYPH;
    a_id != 0 && is_active && is_glyph
}

// Changes glyph's status to the specified one
pub unsafe extern "C" fn change_status_glyph(o_boma: *mut BattleObjectModuleAccessor, status: i32) {
    let a_id = WorkModule::get_int64(o_boma, FIGHTER_MARTH_INSTANCE_WORK_ID_INT_GLYPH_ID);
    let a_boma = smash::app::sv_battle_object::module_accessor(a_id as u32);
    StatusModule::change_status_request_from_script(a_boma, status, true);
}

// Returns glyph's position relative to the world
pub unsafe extern "C" fn get_glyph_position(o_boma: *mut BattleObjectModuleAccessor) -> *const Vector3f {
    let a_id = WorkModule::get_int64(o_boma, FIGHTER_MARTH_INSTANCE_WORK_ID_INT_GLYPH_ID);
    let a_boma = smash::app::sv_battle_object::module_accessor(a_id as u32);
    PostureModule::pos(a_boma)
}

// Sets the glyph's kill flag on
pub unsafe extern "C" fn kill_glyph(o_boma: *mut BattleObjectModuleAccessor) {
    let a_id = WorkModule::get_int64(o_boma, FIGHTER_MARTH_INSTANCE_WORK_ID_INT_GLYPH_ID);
    let a_boma = smash::app::sv_battle_object::module_accessor(a_id as u32);
    WorkModule::on_flag(a_boma, WEAPON_MARTH_GLYPH_INSTANCE_WORK_ID_FLAG_KILL);
}

// Whether glyph is AIR or FLOOR
pub unsafe extern "C" fn get_glyph_type(o_boma: *mut BattleObjectModuleAccessor) -> i32 {
    let a_id = WorkModule::get_int64(o_boma, FIGHTER_MARTH_INSTANCE_WORK_ID_INT_GLYPH_ID);
    let a_boma = smash::app::sv_battle_object::module_accessor(a_id as u32);
    WorkModule::get_int(a_boma, WEAPON_MARTH_GLYPH_INSTANCE_WORK_ID_INT_GLYPH_TYPE)
}

// Spawns glyph article (SHOULD ALWAYS BE USED INSTEAD OF generate_article TO HANDLE ITS TYPE)
pub unsafe extern "C" fn spawn_glyph(o_boma: *mut BattleObjectModuleAccessor, glyph_type: i32) {
    WorkModule::set_int(o_boma, glyph_type, FIGHTER_MARTH_INSTANCE_WORK_ID_INT_GLYPH_REQUEST_TYPE);
    if let Some(glyph) = glyph_article_id() {
        ArticleModule::generate_article(o_boma, glyph, false, -1);
    }
}

// Get owner boma given glyph boma
pub unsafe extern "C" fn get_owner_boma(w_boma: *mut BattleObjectModuleAccessor) -> *mut BattleObjectModuleAccessor {
    let owner_id = WorkModule::get_int(w_boma, *WEAPON_INSTANCE_WORK_ID_INT_LINK_OWNER) as u32;
    smash::app::sv_battle_object::module_accessor(owner_id)
}

// Get owner's dust type given glyph boma
pub unsafe extern "C" fn get_owner_dust(w_boma: *mut BattleObjectModuleAccessor) -> i32 {
    WorkModule::get_int(get_owner_boma(w_boma), FIGHTER_MARTH_INSTANCE_WORK_ID_INT_SELECTED_DUST_TYPE)
}

// Rotate the specified angle around rot
pub unsafe fn apply_body_tilt(boma: *mut BattleObjectModuleAccessor, angle: f32) {
    let rot = Vector3f { x: -angle, y: 0.0, z: 0.0 };
    ModelModule::set_joint_rotate(boma, Hash40::new("rot"), &rot, smash::app::MotionNodeRotateCompose { _address: *MOTION_NODE_ROTATE_COMPOSE_AFTER as u8 }, smash::app::MotionNodeRotateOrder { _address: *MOTION_NODE_ROTATE_ORDER_XYZ as u8 });
}

// Toggle snowflake effects supplimentary to sword trails
pub unsafe fn sword_flake_on(agent: &mut L2CAgentBase) {
    macros::EFFECT_FOLLOW(agent, Hash40::new("weiss_sword_flake"), Hash40::new("sword1"), 0, 0, -6, 0, -90, 0, 1.0, true);
}
pub unsafe fn sword_flake_off(agent: &mut L2CAgentBase) {
    macros::EFFECT_OFF_KIND(agent, Hash40::new("weiss_sword_flake"), false, true);
}

// Toggle entry glyph
pub unsafe fn entry_glyph_on(boma: *mut BattleObjectModuleAccessor) {
    entry_glyph_off(boma);
    let pos = Vector3f { x: 0.0, y: ENTRY_GLYPH_Y, z: 0.0 };
    let rot = Vector3f { x: 90.0, y: 0.0, z: 0.0 };
    let base = EffectModule::req_follow(boma, Hash40::new("weiss_glyph"), Hash40::new("top"), &pos, &rot, ENTRY_GLYPH_SIZE, true, 0, 0, 0, 0, 0, false, false);
    let add = EffectModule::req_follow(boma, Hash40::new("weiss_glyph_add"), Hash40::new("top"), &pos, &rot, ENTRY_GLYPH_SIZE, true, 0, 0, 0, 0, 0, false, false);
    WorkModule::set_int(boma, base as i32, FIGHTER_MARTH_INSTANCE_WORK_ID_INT_ENTRY_GLYPH_HANDLE_BASE);
    WorkModule::set_int(boma, add as i32, FIGHTER_MARTH_INSTANCE_WORK_ID_INT_ENTRY_GLYPH_HANDLE_ADD);
    WorkModule::set_int(boma, 0, FIGHTER_MARTH_INSTANCE_WORK_ID_INT_ENTRY_GLYPH_FRAME);
}
pub unsafe fn entry_glyph_off(boma: *mut BattleObjectModuleAccessor) {
    for handle_id in [FIGHTER_MARTH_INSTANCE_WORK_ID_INT_ENTRY_GLYPH_HANDLE_BASE, FIGHTER_MARTH_INSTANCE_WORK_ID_INT_ENTRY_GLYPH_HANDLE_ADD] {
        let handle = WorkModule::get_int(boma, handle_id);
        if handle != 0 {
            EffectModule::kill(boma, handle as u32, false, true);
            WorkModule::set_int(boma, 0, handle_id);
        }
    }
}

// Entry glyph frame
pub unsafe fn entry_glyph_tick(boma: *mut BattleObjectModuleAccessor) {
    if WorkModule::get_int(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_INT_ENTRY_GLYPH_HANDLE_BASE) == 0 {
        return;
    }

    // Advance frame & toggle off
    WorkModule::inc_int(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_INT_ENTRY_GLYPH_FRAME);
    let frame = WorkModule::get_int(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_INT_ENTRY_GLYPH_FRAME);
    if frame >= ENTRY_GLYPH_FRAMES {
        entry_glyph_off(boma);
        return;
    }

    // Spin glyph layers
    for (handle_id, speed) in [
        (FIGHTER_MARTH_INSTANCE_WORK_ID_INT_ENTRY_GLYPH_HANDLE_BASE, 1.0),
        (FIGHTER_MARTH_INSTANCE_WORK_ID_INT_ENTRY_GLYPH_HANDLE_ADD, -1.0)
    ] {
        let handle = WorkModule::get_int(boma, handle_id);
        if handle != 0 {
            EffectModule::set_rot(boma, handle as u32, &Vector3f { x: 90.0, y: (frame as f32 * speed) % 360.0, z: 0.0 });
        }
    }
}

// Location of ray hit
pub unsafe fn ray_hit(boma: *mut BattleObjectModuleAccessor, start: &Vector2f, ray: &Vector2f) -> Option<Vector2f> {
    let mut out = RayOut { v: Vector2f { x: 0.0, y: 0.0 }, _pad: [0.0; 2] };
    if GroundModule::ray_check_hit_pos(boma, start, ray, &mut out.v, true) {
        Some(out.v)
    } else {
        None
    }
}

// fixes an annoying crash
#[repr(C, align(16))]
struct RayOut {
    v: Vector2f,
    _pad: [f32; 2],
}
