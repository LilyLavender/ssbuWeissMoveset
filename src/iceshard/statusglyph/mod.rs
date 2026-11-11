use super::*;

unsafe extern "C" fn marth_iceshard_glyph_pre(weapon: &mut L2CWeaponCommon) -> L2CValue {
    let boma = weapon.module_accessor;
    let owner_boma = helper::get_owner_boma(boma);

    // Set position based on type
    let lr = PostureModule::lr(boma);
    let mut glyph_type = WorkModule::get_int(owner_boma, FIGHTER_MARTH_INSTANCE_WORK_ID_INT_GLYPH_REQUEST_TYPE);
    let mut pos = *PostureModule::pos(boma);
    pos.x += ICESHARD_GLYPH_OFFSET_X * lr;
    pos.y += ICESHARD_GLYPH_OFFSET_Y;
    if glyph_type == GLYPH_TYPE_FLOOR {
        let ray_start = Vector2f { x: pos.x, y: pos.y };
        let ray = Vector2f { x: 0.0, y: -ICESHARD_FLOOR_RAY_LENGTH };
        let mut hit = Vector2f { x: 0.0, y: 0.0 };
        if GroundModule::ray_check_hit_pos(owner_boma, &ray_start, &ray, &mut hit, true) {
            pos.y = hit.y + ICESHARD_FLOOR_GLYPH_Y_OFFSET;
        } else {
            glyph_type = GLYPH_TYPE_AIR;
        }
    }
    WorkModule::set_int(boma, glyph_type, WEAPON_MARTH_ICESHARD_INSTANCE_WORK_ID_INT_GLYPH_TYPE);
    PostureModule::set_pos(boma, &pos);

    // Run pre
    iceshard_init_settings(boma);
    return 0.into();
}

unsafe extern "C" fn marth_iceshard_glyph_main(weapon: &mut L2CWeaponCommon) -> L2CValue {
    let boma = weapon.module_accessor;
    let owner_boma = helper::get_owner_boma(boma);
    let glyph_id = (*boma).battle_object_id as u64;
    WorkModule::set_int64(owner_boma, glyph_id, FIGHTER_MARTH_INSTANCE_WORK_ID_INT_ICESHARD_ID);
    WorkModule::off_flag(boma, WEAPON_MARTH_ICESHARD_INSTANCE_WORK_ID_FLAG_PATCH_ON);
    MotionModule::change_motion(boma, Hash40::new("glyph"), 0.0, 1.0, false, 0.0, false, false);
    weapon.fastshift(L2CValue::Ptr(marth_iceshard_glyph_main_loop as *const () as _))
}

unsafe extern "C" fn marth_iceshard_glyph_main_loop(weapon: &mut L2CWeaponCommon) -> L2CValue {
    let boma = weapon.module_accessor;
    if WorkModule::is_flag(boma, WEAPON_MARTH_ICESHARD_INSTANCE_WORK_ID_FLAG_KILL) {
        notify_event_msc_cmd!(weapon, Hash40::new("wn_msc_cmd_self_wn_remove"));
    }

    // Handle patch (slipping in ice mode)
    let is_patch = WorkModule::get_int(boma, WEAPON_MARTH_ICESHARD_INSTANCE_WORK_ID_INT_GLYPH_TYPE) == GLYPH_TYPE_FLOOR
    && helper::get_owner_dust(boma) == DUST_TYPE_ICE;
    let patch_on = WorkModule::is_flag(boma, WEAPON_MARTH_ICESHARD_INSTANCE_WORK_ID_FLAG_PATCH_ON);
    if is_patch && !patch_on {
        macros::ATTACK(weapon, 0, 0, Hash40::new("top"), 2.0, 361, 100, 0, 20, 3.5, 0.0, 2.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 1.0, 300, false, false, false, false, false, *COLLISION_SITUATION_MASK_G, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_slip"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_NONE, *ATTACK_REGION_NONE);
        WorkModule::on_flag(boma, WEAPON_MARTH_ICESHARD_INSTANCE_WORK_ID_FLAG_PATCH_ON);
    } else if !is_patch && patch_on {
        AttackModule::clear_all(boma);
        WorkModule::off_flag(boma, WEAPON_MARTH_ICESHARD_INSTANCE_WORK_ID_FLAG_PATCH_ON);
    }
    return 0.into();
}

unsafe extern "C" fn marth_iceshard_glyph_end(weapon: &mut L2CWeaponCommon) -> L2CValue {
    EffectModule::kill_kind(weapon.module_accessor, Hash40::new("weiss_glyph"), true, true);
    AttackModule::clear_all(weapon.module_accessor);
    return 0.into();
}

unsafe extern "C" fn marth_iceshard_effect_glyph(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        let boma = agent.module_accessor;
        let status = StatusModule::status_kind(boma);
        if status == WEAPON_MARTH_ICESHARD_STATUS_KIND_GLYPH {
            if WorkModule::get_int(boma, WEAPON_MARTH_ICESHARD_INSTANCE_WORK_ID_INT_GLYPH_TYPE) == GLYPH_TYPE_FLOOR {
                // Floor
                macros::EFFECT(agent, Hash40::new("weiss_glyph"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.5, 0, 0, 0, 0, 0, 0, true);
            } else {
                // Air
                let facing = PostureModule::lr(boma);
                macros::EFFECT(agent, Hash40::new("weiss_glyph"), Hash40::new("top"), 0, 0, 0, 90, 30.0 * facing, 0, 0.5, 0, 0, 0, 0, 0, 0, true);
            }
        }
    }
}

pub fn install() {
    Agent::new("marth_iceshard")
        .status(Pre, WEAPON_MARTH_ICESHARD_STATUS_KIND_GLYPH, marth_iceshard_glyph_pre)
        .status(Main, WEAPON_MARTH_ICESHARD_STATUS_KIND_GLYPH, marth_iceshard_glyph_main)
        .status(End, WEAPON_MARTH_ICESHARD_STATUS_KIND_GLYPH, marth_iceshard_glyph_end)
        .effect_acmd("effect_glyph", marth_iceshard_effect_glyph, Default)
        .install();
}
