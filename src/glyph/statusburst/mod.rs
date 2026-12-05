use super::*;

unsafe extern "C" fn marth_glyph_burst_pre(weapon: &mut L2CWeaponCommon) -> L2CValue {
    glyph_init_settings(weapon.module_accessor);
    return 0.into();
}

unsafe extern "C" fn marth_glyph_burst_main(weapon: &mut L2CWeaponCommon) -> L2CValue {
    let boma = weapon.module_accessor;
    WorkModule::set_int(boma, 0, WEAPON_MARTH_GLYPH_INSTANCE_WORK_ID_INT_FRAME);
    MotionModule::change_motion(boma, Hash40::new("glyph"), 0.0, 1.0, false, 0.0, false, false);
    if statusglyph::glyph_is_floor(boma)
    && statusglyph::glyph_slope_deg(boma).abs() <= GLYPH_SLOPE_FLAT_DEG {
        macros::EFFECT(weapon, Hash40::new("sys_bomb_b"), Hash40::new("top"), 0, 2, 0, 0, 0, 0, 0.9, 0, 0, 0, 0, 0, 0, false);
    } else {
        macros::EFFECT(weapon, Hash40::new("sys_bomb_a"), Hash40::new("top"), 0, 4, 0, 0, 0, 0, 1.0, 0, 0, 0, 0, 0, 0, false);
    }
    SoundModule::play_se(boma, Hash40::new("se_common_bomb_m"), true, false, false, false, smash::app::enSEType(0));
    weapon.fastshift(L2CValue::Ptr(marth_glyph_burst_main_loop as *const () as _))
}

unsafe extern "C" fn marth_glyph_burst_main_loop(weapon: &mut L2CWeaponCommon) -> L2CValue {
    let boma = weapon.module_accessor;
    if StopModule::is_stop(boma) {
        return 0.into();
    }

    // Handle frames
    WorkModule::inc_int(boma, WEAPON_MARTH_GLYPH_INSTANCE_WORK_ID_INT_FRAME);
    let frame = WorkModule::get_int(boma, WEAPON_MARTH_GLYPH_INSTANCE_WORK_ID_INT_FRAME);
    if frame == 1 {
        macros::ATTACK(weapon, 0, 0, Hash40::new("top"), 10.0, 361, 80, 0, 55, 9.0, 0.0, 4.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_BOMB, *ATTACK_REGION_NONE);
    }
    if frame == 4 {
        AttackModule::clear_all(boma);
    }
    if frame >= BURST_LIFE_FRAMES {
        notify_event_msc_cmd!(weapon, Hash40::new("wn_msc_cmd_self_wn_remove"));
    }
    return 0.into();
}

unsafe extern "C" fn marth_glyph_burst_end(weapon: &mut L2CWeaponCommon) -> L2CValue {
    AttackModule::clear_all(weapon.module_accessor);
    return 0.into();
}

pub fn install() {
    Agent::new("weiss_glyph")
        .status(Pre, WEAPON_MARTH_GLYPH_STATUS_KIND_BURST, marth_glyph_burst_pre)
        .status(Main, WEAPON_MARTH_GLYPH_STATUS_KIND_BURST, marth_glyph_burst_main)
        .status(End, WEAPON_MARTH_GLYPH_STATUS_KIND_BURST, marth_glyph_burst_end)
        .install();
}
