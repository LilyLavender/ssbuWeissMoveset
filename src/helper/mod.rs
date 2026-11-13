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
    ArticleModule::generate_article(o_boma, FIGHTER_MARTH_GENERATE_ARTICLE_GLYPH, false, -1);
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
