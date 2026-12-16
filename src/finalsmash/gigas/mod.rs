use super::*;

// HELPERS
// Place Gigas at the location it should be at
unsafe fn place_gigas(boma: *mut BattleObjectModuleAccessor, owner_boma: *mut BattleObjectModuleAccessor) {
    let lr = PostureModule::lr(owner_boma);
    let x = WorkModule::get_float(owner_boma, FIGHTER_MARTH_INSTANCE_WORK_ID_FLOAT_FINAL_GIGAS_X) - PostureModule::pos_x(owner_boma);
    let y = WorkModule::get_float(owner_boma, FIGHTER_MARTH_INSTANCE_WORK_ID_FLOAT_FINAL_GIGAS_Y) - PostureModule::pos_y(owner_boma);
    PostureModule::set_lr(boma, lr);
    ModelModule::set_joint_translate(boma, Hash40::new("trans"), &Vector3f { x: x / FINAL_GIGAS_SCALE, y: y / FINAL_GIGAS_SCALE, z: 0.0 }, false, false);
    ModelModule::set_joint_rotate(boma, Hash40::new("rot"), &Vector3f { x: 0.0, y: 90.0 * lr, z: 0.0 }, smash::app::MotionNodeRotateCompose { _address: *MOTION_NODE_ROTATE_COMPOSE_AFTER as u8 }, smash::app::MotionNodeRotateOrder { _address: *MOTION_NODE_ROTATE_ORDER_XYZ as u8 });
}

// Summon Gigas, effects, etc
unsafe fn summon_gigas(weapon: &mut L2CWeaponCommon) {
    let boma = weapon.module_accessor;
    let owner_boma = helper::get_owner_boma(boma);
    WorkModule::on_flag(owner_boma, FIGHTER_MARTH_INSTANCE_WORK_ID_FLAG_FINAL_GIGAS_ACTIVE);
    WorkModule::set_int(owner_boma, 0, FIGHTER_MARTH_INSTANCE_WORK_ID_INT_FINAL_GIGAS_FRAME);

    // Select location to place Gigas
    let x = PostureModule::pos_x(owner_boma) + FINAL_GIGAS_OFFSET_X * PostureModule::lr(owner_boma);
    let owner_y = PostureModule::pos_y(owner_boma);
    let floor = helper::ray_hit(owner_boma, &Vector2f { x: x, y: owner_y + FINAL_GIGAS_FLOOR_RAY_UP }, &Vector2f { x: 0.0, y: -FINAL_GIGAS_FLOOR_RAY_LENGTH });
    let (y, motion) = match floor {
        Some(hit) => (hit.y, "attack_max"),
        None => (owner_y, "attack_air_max")
    };
    WorkModule::set_float(owner_boma, x, FIGHTER_MARTH_INSTANCE_WORK_ID_FLOAT_FINAL_GIGAS_X);
    WorkModule::set_float(owner_boma, y, FIGHTER_MARTH_INSTANCE_WORK_ID_FLOAT_FINAL_GIGAS_Y);

    // Model, motion
    PostureModule::set_scale(boma, FINAL_GIGAS_SCALE, false);
    VisibilityModule::set_whole(boma, true);
    HitModule::set_whole(boma, smash::app::HitStatus(*HIT_STATUS_OFF), 0);
    MotionModule::change_motion(boma, Hash40::new(motion), 0.0, 0.25, false, 0.0, false, false);
    place_gigas(boma, owner_boma);
    macros::FLASH(weapon, 1, 1, 1, 1);
    macros::FLASH_FRM(weapon, FINAL_GIGAS_FLASH_FRAMES, 1, 1, 1, 0);

    // Effects
    let ZERO = Vector3f{ x: 0.0, y: 0.0, z: 0.0 };
    EffectModule::req(owner_boma, Hash40::new("weiss_pillar_freeze"), &Vector3f{ x: x, y: y, z: 0.0 }, &ZERO, 2.0, 0, -1, false, 0);
    EffectModule::req(owner_boma, Hash40::new("marth_final_flash"), &Vector3f{ x: x, y: y + 25.0, z: 0.0 }, &ZERO, 3.0, 0, -1, false, 0);

    // Glyph
    let pos = Vector3f { x: 0.0, y: y - owner_y + GLYPH_FLOOR_Y_OFFSET, z: FINAL_GIGAS_OFFSET_X };
    let rot = Vector3f { x: 90.0, y: 0.0, z: 0.0 };
    let base = EffectModule::req_follow(owner_boma, Hash40::new("weiss_glyph_gigas"), Hash40::new("top"), &pos, &rot, FINAL_GIGAS_GLYPH_SIZE, true, 0, 0, 0, 0, 0, false, false);
    let add = EffectModule::req_follow(owner_boma, Hash40::new("weiss_glyph_gigas_add"), Hash40::new("top"), &pos, &rot, FINAL_GIGAS_GLYPH_SIZE, true, 0, 0, 0, 0, 0, false, false);
    WorkModule::set_int(owner_boma, base as i32, FIGHTER_MARTH_INSTANCE_WORK_ID_INT_FINAL_GLYPH_HANDLE_BASE);
    WorkModule::set_int(owner_boma, add as i32, FIGHTER_MARTH_INSTANCE_WORK_ID_INT_FINAL_GLYPH_HANDLE_ADD);
}

// Spin glyph layers
unsafe fn spin_gigas_glyph(owner_boma: *mut BattleObjectModuleAccessor, frame: i32) {
    for (handle_id, speed) in [
        (FIGHTER_MARTH_INSTANCE_WORK_ID_INT_FINAL_GLYPH_HANDLE_BASE, 1.0),
        (FIGHTER_MARTH_INSTANCE_WORK_ID_INT_FINAL_GLYPH_HANDLE_ADD, -1.0)
    ] {
        let handle = WorkModule::get_int(owner_boma, handle_id);
        if handle != 0 {
            EffectModule::set_rot(owner_boma, handle as u32, &Vector3f{ x: 90.0, y: (frame as f32 * speed) % 360.0, z: 0.0 });
        }
    }
}

// Remove glyph
pub unsafe fn remove_gigas_glyph(owner_boma: *mut BattleObjectModuleAccessor) {
    WorkModule::set_int(owner_boma, 0, FIGHTER_MARTH_INSTANCE_WORK_ID_INT_FINAL_GLYPH_HANDLE_BASE);
    WorkModule::set_int(owner_boma, 0, FIGHTER_MARTH_INSTANCE_WORK_ID_INT_FINAL_GLYPH_HANDLE_ADD);
    EffectModule::kill_kind(owner_boma, Hash40::new("weiss_glyph_gigas"), false, true);
    EffectModule::kill_kind(owner_boma, Hash40::new("weiss_glyph_gigas_add"), false, true);
}

// STATUS
unsafe extern "C" fn marth_gigas_pre(weapon: &mut L2CWeaponCommon) -> L2CValue {
    StatusModule::init_settings(
        weapon.module_accessor,
        smash::app::SituationKind(*SITUATION_KIND_AIR),
        *WEAPON_KINETIC_TYPE_NONE,
        GROUND_CORRECT_KIND_NONE.into(),
        smash::app::GroundCliffCheckKind(0),
        false,
        WEAPON_STATUS_WORK_KEEP_FLAG_NONE_FLAG.into(),
        *WEAPON_STATUS_WORK_KEEP_FLAG_NONE_INT,
        WEAPON_STATUS_WORK_KEEP_FLAG_NONE_FLOAT.into(),
        0
    );
    0.into()
}

unsafe extern "C" fn marth_gigas_main(weapon: &mut L2CWeaponCommon) -> L2CValue {
    let owner_boma = helper::get_owner_boma(weapon.module_accessor);
    if !WorkModule::is_flag(owner_boma, FIGHTER_MARTH_INSTANCE_WORK_ID_FLAG_FINAL_GIGAS_ACTIVE) {
        summon_gigas(weapon);
    }
    weapon.fastshift(L2CValue::Ptr(marth_gigas_main_loop as *const () as _))
}

unsafe extern "C" fn marth_gigas_main_loop(weapon: &mut L2CWeaponCommon) -> L2CValue {
    let boma = weapon.module_accessor;
    let owner_boma = helper::get_owner_boma(boma);
    WorkModule::inc_int(owner_boma, FIGHTER_MARTH_INSTANCE_WORK_ID_INT_FINAL_GIGAS_FRAME);
    let frame = WorkModule::get_int(owner_boma, FIGHTER_MARTH_INSTANCE_WORK_ID_INT_FINAL_GIGAS_FRAME);

    place_gigas(boma, owner_boma);

    // If Gigas done, fade out & remove
    if WorkModule::is_flag(owner_boma, FIGHTER_MARTH_INSTANCE_WORK_ID_FLAG_FINAL_GIGAS_DONE) {
        ModelModule::set_alpha(boma, (1.0 - frame as f32 / FINAL_GIGAS_FADE_FRAMES as f32).max(0.0));
        if frame >= FINAL_GIGAS_FADE_FRAMES {
            WorkModule::off_flag(owner_boma, FIGHTER_MARTH_INSTANCE_WORK_ID_FLAG_FINAL_GIGAS_ACTIVE);
            notify_event_msc_cmd!(weapon, Hash40::new("wn_msc_cmd_self_wn_remove"));
        }
        return 0.into();
    }

    // Effects
    spin_gigas_glyph(owner_boma, frame);
    if frame == FINAL_GIGAS_FLASH_FRAMES {
        macros::COL_NORMAL(weapon);
    }
    if frame == FINAL_GIGAS_STARTUP_FRAMES {
        MotionModule::set_rate(boma, 1.0);
    }

    // Init vars for each step
    let (lunge, swing, swing_end, done) = if MotionModule::motion_kind(boma) == smash::hash40("attack_air_max") {
        (16.0, 24.0, 31.0, 58.0)
    } else {
        (5.0, 11.0, 18.0, 45.0)
    };
    let motion_frame = MotionModule::frame(boma);
    let hit = if motion_frame < lunge || motion_frame >= swing_end {
        FINAL_HIT_TYPE_STARTUP
    } else if motion_frame < swing {
        FINAL_HIT_TYPE_PARALYZER
    } else {
        FINAL_HIT_TYPE_LAUNCHER
    };
        
    // Sword trails
    let hit_prev = WorkModule::get_int(owner_boma, FIGHTER_MARTH_INSTANCE_WORK_ID_INT_FINAL_GIGAS_HIT);
    if hit == FINAL_HIT_TYPE_PARALYZER && hit_prev == FINAL_HIT_TYPE_STARTUP {
        macros::AFTER_IMAGE4_ON_arg29(weapon, Hash40::new("tex_marth_sword1"), Hash40::new("tex_marth_sword2"), 10, Hash40::new("handr"), 1.2, 0.5, 2.0, Hash40::new("handr"), 1.2, 0.5, 27.4, true, Hash40::new("marth_sword_blue"), Hash40::new("handr"), 1.2, 0.5, 0, 0, 0, 0, 1, 0, *EFFECT_AXIS_X, 0, *TRAIL_BLEND_ALPHA, 101, *TRAIL_CULL_NONE, 1.4, 0.2);
    }
    if hit == FINAL_HIT_TYPE_STARTUP && hit_prev != FINAL_HIT_TYPE_STARTUP {
        macros::AFTER_IMAGE_OFF(weapon, 8);
    }
    WorkModule::set_int(owner_boma, hit, FIGHTER_MARTH_INSTANCE_WORK_ID_INT_FINAL_GIGAS_HIT);

    // End
    if frame > FINAL_GIGAS_STARTUP_FRAMES && motion_frame >= done {
        let x = WorkModule::get_float(owner_boma, FIGHTER_MARTH_INSTANCE_WORK_ID_FLOAT_FINAL_GIGAS_X);
        let y = WorkModule::get_float(owner_boma, FIGHTER_MARTH_INSTANCE_WORK_ID_FLOAT_FINAL_GIGAS_Y);
        EffectModule::req(owner_boma, Hash40::new("weiss_pillar_freeze"), &Vector3f { x: x, y: y + 25.0, z: 0.0 }, &Vector3f { x: 0.0, y: 0.0, z: 0.0 }, 2.5, 0, -1, false, 0);
        SoundModule::play_se(owner_boma, Hash40::new("se_common_frieze_ll"), true, false, false, false, smash::app::enSEType(0));
        remove_gigas_glyph(owner_boma);
        WorkModule::on_flag(owner_boma, FIGHTER_MARTH_INSTANCE_WORK_ID_FLAG_FINAL_GIGAS_DONE);
        WorkModule::set_int(owner_boma, 0, FIGHTER_MARTH_INSTANCE_WORK_ID_INT_FINAL_GIGAS_FRAME);
    }

    0.into()
}

unsafe extern "C" fn marth_gigas_end(weapon: &mut L2CWeaponCommon) -> L2CValue {
    let owner_boma = helper::get_owner_boma(weapon.module_accessor);
    WorkModule::set_int(owner_boma, 0, FIGHTER_MARTH_INSTANCE_WORK_ID_INT_FINAL_GIGAS_HIT);
    remove_gigas_glyph(owner_boma);
    0.into()
}

unsafe extern "C" fn marth_gigas_exec(weapon: &mut L2CWeaponCommon) -> L2CValue {
    let owner_boma = helper::get_owner_boma(weapon.module_accessor);
    if WorkModule::is_flag(owner_boma, FIGHTER_MARTH_INSTANCE_WORK_ID_FLAG_FINAL_GIGAS_ACTIVE) {
        place_gigas(weapon.module_accessor, owner_boma);
    }
    0.into()
}

// ACMD
unsafe extern "C" fn blank_acmd(_agent: &mut L2CAgentBase) {}

pub fn install() {
    Agent::new("marth_gigas")
        .status(Pre, *WEAPON_PIT_HORSE_STATUS_KIND_FINAL, marth_gigas_pre)
        .status(Main, *WEAPON_PIT_HORSE_STATUS_KIND_FINAL, marth_gigas_main)
        .status(End, *WEAPON_PIT_HORSE_STATUS_KIND_FINAL, marth_gigas_end)
        .status(Exec, *WEAPON_PIT_HORSE_STATUS_KIND_FINAL, marth_gigas_exec)
        .status(ExecStop, *WEAPON_PIT_HORSE_STATUS_KIND_FINAL, marth_gigas_exec)
        .status(Pre, *WEAPON_PIT_HORSE_STATUS_KIND_FINAL_ATTACK, marth_gigas_pre)
        .status(Main, *WEAPON_PIT_HORSE_STATUS_KIND_FINAL_ATTACK, marth_gigas_main)
        .status(End, *WEAPON_PIT_HORSE_STATUS_KIND_FINAL_ATTACK, marth_gigas_end)
        .status(Exec, *WEAPON_PIT_HORSE_STATUS_KIND_FINAL_ATTACK, marth_gigas_exec)
        .status(ExecStop, *WEAPON_PIT_HORSE_STATUS_KIND_FINAL_ATTACK, marth_gigas_exec)
        .game_acmd("game_attackmax", blank_acmd, Default)
        .game_acmd("game_attackairmax", blank_acmd, Default)
        .effect_acmd("effect_attackmax", blank_acmd, Default)
        .effect_acmd("effect_attackairmax", blank_acmd, Default)
        .sound_acmd("sound_attackmax", blank_acmd, Default)
        .sound_acmd("sound_attackairmax", blank_acmd, Default)
        .install();
}
