use super::*;

unsafe extern "C" fn marth_iceshard_pillar_pre(weapon: &mut L2CWeaponCommon) -> L2CValue {
    iceshard_init_settings(weapon.module_accessor);
    return 0.into();
}

unsafe extern "C" fn marth_iceshard_pillar_main(weapon: &mut L2CWeaponCommon) -> L2CValue {
    let boma = weapon.module_accessor;
    WorkModule::set_int(boma, 0, WEAPON_MARTH_ICESHARD_INSTANCE_WORK_ID_INT_FRAME);
    MotionModule::change_motion(boma, Hash40::new("glyph"), 0.0, 1.0, false, 0.0, false, false);
    macros::EFFECT(weapon, Hash40::new("weiss_ice_sword_1_l"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.4, 0, 0, 0, 0, 0, 0, false);
    SoundModule::play_se(boma, Hash40::new("se_common_frieze_ll"), true, false, false, false, smash::app::enSEType(0));
    weapon.fastshift(L2CValue::Ptr(marth_iceshard_pillar_main_loop as *const () as _))
}

unsafe extern "C" fn marth_iceshard_pillar_main_loop(weapon: &mut L2CWeaponCommon) -> L2CValue {
    let boma = weapon.module_accessor;
    if StopModule::is_stop(boma) {
        return 0.into();
    }

    // Handle frames
    WorkModule::inc_int(boma, WEAPON_MARTH_ICESHARD_INSTANCE_WORK_ID_INT_FRAME);
    let frame = WorkModule::get_int(boma, WEAPON_MARTH_ICESHARD_INSTANCE_WORK_ID_INT_FRAME);
    if frame == 2 {
        let (attr, sound) = if helper::get_owner_dust(boma) == DUST_TYPE_ICE {
            (Hash40::new("collision_attr_ice"), *COLLISION_SOUND_ATTR_FREEZE)
        } else {
            (Hash40::new("collision_attr_normal"), *COLLISION_SOUND_ATTR_MAGIC)
        };
        macros::ATTACK(weapon, 0, 0, Hash40::new("top"), 12.0, 80, 85, 0, 50, 5.0, 0.0, 3.0, 0.0, Some(0.0), Some(24.0), Some(0.0), 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, attr, *ATTACK_SOUND_LEVEL_M, sound, *ATTACK_REGION_NONE);
    }
    if frame == 7 {
        AttackModule::clear_all(boma);
    }
    if frame >= ICESHARD_PILLAR_LIFE_FRAMES {
        notify_event_msc_cmd!(weapon, Hash40::new("wn_msc_cmd_self_wn_remove"));
    }
    return 0.into();
}

unsafe extern "C" fn marth_iceshard_pillar_end(weapon: &mut L2CWeaponCommon) -> L2CValue {
    AttackModule::clear_all(weapon.module_accessor);
    EffectModule::kill_kind(weapon.module_accessor, Hash40::new("weiss_ice_sword_1_l"), true, true);
    return 0.into();
}

pub fn install() {
    Agent::new("marth_iceshard")
        .status(Pre, WEAPON_MARTH_ICESHARD_STATUS_KIND_PILLAR, marth_iceshard_pillar_pre)
        .status(Main, WEAPON_MARTH_ICESHARD_STATUS_KIND_PILLAR, marth_iceshard_pillar_main)
        .status(End, WEAPON_MARTH_ICESHARD_STATUS_KIND_PILLAR, marth_iceshard_pillar_end)
        .install();
}
