use super::*;

unsafe extern "C" fn marth_glyph_pre(weapon: &mut L2CWeaponCommon) -> L2CValue {
    let boma = weapon.module_accessor;
    let owner_boma = helper::get_owner_boma(boma);

    // Set position based on type
    let lr = PostureModule::lr(boma);
    let mut glyph_type = WorkModule::get_int(owner_boma, FIGHTER_MARTH_INSTANCE_WORK_ID_INT_GLYPH_REQUEST_TYPE);
    let mut pos = *PostureModule::pos(boma);
    pos.x += GLYPH_OFFSET_X * lr;
    pos.y += GLYPH_OFFSET_Y;
    if glyph_type == GLYPH_TYPE_FLOOR {
        // Raycheck. If misses, sets type to air
        let ray_start = Vector2f { x: pos.x, y: pos.y };
        let ray = Vector2f { x: 0.0, y: -GLYPH_FLOOR_RAY_LENGTH };
        if let Some(hit) = helper::ray_hit(owner_boma, &ray_start, &ray) {
            // Calculate whether glyph is able to be placed w/ additional raychecks
            let max_rise = GLYPH_SLOPE_SAMPLE_X * GLYPH_SLOPE_MAX_DEG.to_radians().tan();
            let mut side_y = [None, None];
            let mut too_steep = false;
            for (i, side) in [-1.0, 1.0].iter().enumerate() {
                let side_start = Vector2f { x: ray_start.x + GLYPH_SLOPE_SAMPLE_X * side, y: ray_start.y };
                if let Some(side_hit) = helper::ray_hit(owner_boma, &side_start, &ray) {
                    let rise = (side_hit.y - hit.y).abs();
                    if rise <= max_rise {
                        side_y[i] = Some(side_hit.y);
                    } else if rise < GLYPH_SLOPE_LEDGE_DROP {
                        too_steep = true;
                    }
                }
            }

            if too_steep {
                // Too steep, make air
                glyph_type = GLYPH_TYPE_AIR;
            } else {
                // Not too steep, calc & set slope
                pos.y = hit.y + GLYPH_FLOOR_Y_OFFSET;
                let slope = match side_y {
                    [Some(left), Some(right)] => (right - left).atan2(2.0 * GLYPH_SLOPE_SAMPLE_X),
                    [Some(left), None] => (hit.y - left).atan2(GLYPH_SLOPE_SAMPLE_X),
                    [None, Some(right)] => (right - hit.y).atan2(GLYPH_SLOPE_SAMPLE_X),
                    [None, None] => 0.0,
                };
                WorkModule::set_int(owner_boma, (slope.to_degrees() * 100.0) as i32, FIGHTER_MARTH_INSTANCE_WORK_ID_INT_GLYPH_SLOPE_CDEG);
            }
        } else {
            glyph_type = GLYPH_TYPE_AIR;
        }
    }
    WorkModule::set_int(boma, glyph_type, WEAPON_MARTH_GLYPH_INSTANCE_WORK_ID_INT_GLYPH_TYPE);
    PostureModule::set_pos(boma, &pos);

    // Run pre
    glyph_init_settings(boma);
    return 0.into();
}

unsafe extern "C" fn marth_glyph_main(weapon: &mut L2CWeaponCommon) -> L2CValue {
    let boma = weapon.module_accessor;
    let owner_boma = helper::get_owner_boma(boma);
    let glyph_id = (*boma).battle_object_id as u64;
    WorkModule::set_int64(owner_boma, glyph_id, FIGHTER_MARTH_INSTANCE_WORK_ID_INT_GLYPH_ID);
    WorkModule::off_flag(boma, WEAPON_MARTH_GLYPH_INSTANCE_WORK_ID_FLAG_PATCH_ON);
    MotionModule::change_motion(boma, Hash40::new("glyph"), 0.0, 1.0, false, 0.0, false, false);

    // Summon glyph effects
    WorkModule::set_int(boma, 0, WEAPON_MARTH_GLYPH_INSTANCE_WORK_ID_INT_FRAME);
    let pos = Vector3f { x: 0.0, y: 0.0, z: 0.0 };
    let rot = glyph_layer_rot(boma, 0.0);
    let size = if glyph_is_floor(boma) { GLYPH_FLOOR_SIZE } else { GLYPH_AIR_SIZE };
    let base = EffectModule::req_follow(boma, Hash40::new("weiss_glyph"), Hash40::new("top"), &pos, &rot, size, true, 0, 0, 0, 0, 0, false, false);
    let add = EffectModule::req_follow(boma, Hash40::new("weiss_glyph_add"), Hash40::new("top"), &pos, &rot, size, true, 0, 0, 0, 0, 0, false, false);
    WorkModule::set_int(boma, base as i32, WEAPON_MARTH_GLYPH_INSTANCE_WORK_ID_INT_HANDLE_BASE);
    WorkModule::set_int(boma, add as i32, WEAPON_MARTH_GLYPH_INSTANCE_WORK_ID_INT_HANDLE_ADD);
    weapon.fastshift(L2CValue::Ptr(marth_glyph_main_loop as *const () as _))
}

// True if glyph is floor, false if ground
pub unsafe fn glyph_is_floor(boma: *mut BattleObjectModuleAccessor) -> bool {
    WorkModule::get_int(boma, WEAPON_MARTH_GLYPH_INSTANCE_WORK_ID_INT_GLYPH_TYPE) == GLYPH_TYPE_FLOOR
}

// Slope of the floor glyph sits on
pub unsafe fn glyph_slope_deg(boma: *mut BattleObjectModuleAccessor) -> f32 {
    if !glyph_is_floor(boma) {
        return 0.0;
    }
    WorkModule::get_int(helper::get_owner_boma(boma), FIGHTER_MARTH_INSTANCE_WORK_ID_INT_GLYPH_SLOPE_CDEG) as f32 / 100.0
}

// Return vector to rotate glyph layer by given angle
unsafe fn glyph_layer_rot(boma: *mut BattleObjectModuleAccessor, spin: f32) -> Vector3f {
    if glyph_is_floor(boma) {
        return Vector3f { x: 90.0, y: spin, z: glyph_slope_deg(boma) };
    }
    // 🫩
    let (sy, cy) = (GLYPH_AIR_YAW * PostureModule::lr(boma)).to_radians().sin_cos();
    let (ss, cs) = spin.to_radians().sin_cos();
    Vector3f { x: (sy * ss).atan2(cy).to_degrees(), y: (sy * cs).asin().to_degrees(), z: ss.atan2(cy * cs).to_degrees() }
}

unsafe extern "C" fn marth_glyph_main_loop(weapon: &mut L2CWeaponCommon) -> L2CValue {
    let boma = weapon.module_accessor;
    if WorkModule::is_flag(boma, WEAPON_MARTH_GLYPH_INSTANCE_WORK_ID_FLAG_KILL) {
        notify_event_msc_cmd!(weapon, Hash40::new("wn_msc_cmd_self_wn_remove"));
    }

    // Spin glyph layers
    WorkModule::inc_int(boma, WEAPON_MARTH_GLYPH_INSTANCE_WORK_ID_INT_FRAME);
    let frame = WorkModule::get_int(boma, WEAPON_MARTH_GLYPH_INSTANCE_WORK_ID_INT_FRAME) as f32;
    for (handle_id, speed) in [
        (WEAPON_MARTH_GLYPH_INSTANCE_WORK_ID_INT_HANDLE_BASE, 1.0),
        (WEAPON_MARTH_GLYPH_INSTANCE_WORK_ID_INT_HANDLE_ADD, -1.0)
    ] {
        let handle = WorkModule::get_int(boma, handle_id);
        if handle != 0 {
            EffectModule::set_rot(boma, handle as u32, &glyph_layer_rot(boma, (frame * speed) % 360.0));
        }
    }

    // Handle patch (slipping in ice mode)
    let is_patch = WorkModule::get_int(boma, WEAPON_MARTH_GLYPH_INSTANCE_WORK_ID_INT_GLYPH_TYPE) == GLYPH_TYPE_FLOOR
    && helper::get_owner_dust(boma) == DUST_TYPE_ICE;
    let patch_on = WorkModule::is_flag(boma, WEAPON_MARTH_GLYPH_INSTANCE_WORK_ID_FLAG_PATCH_ON);
    if is_patch && !patch_on {
        glyph_snow_on(boma);
        macros::ATTACK(weapon, 0, 0, Hash40::new("top"), 2.0, 361, 100, 0, 20, 3.5, 0.0, 2.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 1.0, 300, false, false, false, false, false, *COLLISION_SITUATION_MASK_G, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_slip"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_NONE, *ATTACK_REGION_NONE);
        WorkModule::on_flag(boma, WEAPON_MARTH_GLYPH_INSTANCE_WORK_ID_FLAG_PATCH_ON);
    } else if !is_patch && patch_on {
        glyph_snow_off(boma);
        AttackModule::clear_all(boma);
        WorkModule::off_flag(boma, WEAPON_MARTH_GLYPH_INSTANCE_WORK_ID_FLAG_PATCH_ON);
    }
    return 0.into();
}

// Snowfall over ice patch
unsafe fn glyph_snow_on(boma: *mut BattleObjectModuleAccessor) {
    glyph_snow_off(boma);
    let pos = Vector3f { x: 0.0, y: 14.0, z: 0.0 };
    let rot = Vector3f { x: 0.0, y: 0.0, z: 0.0 };
    let handle = EffectModule::req_follow(boma, Hash40::new("weiss_snow_flake"), Hash40::new("top"), &pos, &rot, 1.0, true, 0, 0, 0, 0, 0, false, false);
    WorkModule::set_int(helper::get_owner_boma(boma), handle as i32, FIGHTER_MARTH_INSTANCE_WORK_ID_INT_GLYPH_SNOW_HANDLE);
}
unsafe fn glyph_snow_off(boma: *mut BattleObjectModuleAccessor) {
    let owner_boma = helper::get_owner_boma(boma);
    let handle = WorkModule::get_int(owner_boma, FIGHTER_MARTH_INSTANCE_WORK_ID_INT_GLYPH_SNOW_HANDLE);
    if handle != 0 {
        EffectModule::kill(boma, handle as u32, false, true);
        WorkModule::set_int(owner_boma, 0, FIGHTER_MARTH_INSTANCE_WORK_ID_INT_GLYPH_SNOW_HANDLE);
    }
}

unsafe extern "C" fn marth_glyph_end(weapon: &mut L2CWeaponCommon) -> L2CValue {
    for handle_id in [WEAPON_MARTH_GLYPH_INSTANCE_WORK_ID_INT_HANDLE_BASE, WEAPON_MARTH_GLYPH_INSTANCE_WORK_ID_INT_HANDLE_ADD] {
        let handle = WorkModule::get_int(weapon.module_accessor, handle_id);
        if handle != 0 {
            EffectModule::kill(weapon.module_accessor, handle as u32, true, true);
            WorkModule::set_int(weapon.module_accessor, 0, handle_id);
        }
    }
    EffectModule::kill_kind(weapon.module_accessor, Hash40::new("weiss_glyph"), true, true);
    EffectModule::kill_kind(weapon.module_accessor, Hash40::new("weiss_glyph_add"), true, true);
    glyph_snow_off(weapon.module_accessor);
    AttackModule::clear_all(weapon.module_accessor);
    return 0.into();
}

unsafe extern "C" fn marth_glyph_effect_glyph(_agent: &mut L2CAgentBase) {}

pub fn install() {
    Agent::new("marth_glyph")
        .status(Pre, WEAPON_MARTH_GLYPH_STATUS_KIND_GLYPH, marth_glyph_pre)
        .status(Main, WEAPON_MARTH_GLYPH_STATUS_KIND_GLYPH, marth_glyph_main)
        .status(End, WEAPON_MARTH_GLYPH_STATUS_KIND_GLYPH, marth_glyph_end)
        .effect_acmd("effect_glyph", marth_glyph_effect_glyph, Default)
        .install();
}
