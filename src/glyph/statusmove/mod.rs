use super::*;

unsafe extern "C" fn marth_glyph_move_pre(weapon: &mut L2CWeaponCommon) -> L2CValue {
    StatusModule::init_settings(
        weapon.module_accessor, 
        smash::app::SituationKind(*SITUATION_KIND_AIR), 
        *WEAPON_KINETIC_TYPE_NORMAL, 
        GROUND_CORRECT_KIND_KEEP.into(), 
        smash::app::GroundCliffCheckKind(0), 
        false, 
        *WEAPON_STATUS_WORK_KEEP_FLAG_ALL_FLAG, 
        *WEAPON_STATUS_WORK_KEEP_FLAG_ALL_INT, 
        *WEAPON_STATUS_WORK_KEEP_FLAG_ALL_FLOAT, 
        0
    );
    return 0.into();
}

unsafe extern "C" fn marth_glyph_move_main(weapon: &mut L2CWeaponCommon) -> L2CValue {
    let boma = weapon.module_accessor;
    // Find nearest player and aim at them, otherwise go straight forward
    // todo maybe have it not track through walls...
    let (speed_x, speed_y) = match find_shard_target(boma) {
        Some((dx, dy)) => {
            let c = (dx * dx + dy * dy).sqrt();
            (dx / c * ICESHARD_HOMING_SPEED, dy / c * ICESHARD_HOMING_SPEED)
        }
        None => (PostureModule::lr(boma) * ICESHARD_HOMING_SPEED, 0.0),
    };

    // Set speed
    sv_kinetic_energy!(set_speed, weapon, *WEAPON_KINETIC_ENERGY_RESERVE_ID_NORMAL, speed_x, speed_y);
    let rot_x = speed_y.atan2(speed_x).to_degrees();
    PostureModule::set_rot(boma, &Vector3f{ x: rot_x, y: 0.0, z: 0.0 }, 0);

    WorkModule::set_int(boma, ICESHARD_LIFE_FRAMES, WEAPON_MARTH_GLYPH_INSTANCE_WORK_ID_INT_LIFE);
    MotionModule::change_motion(boma, Hash40::new("move"), 0.0, 1.0, false, 0.0, false, false);

    weapon.global_table[SUB_STATUS].assign(&L2CValue::Ptr(marth_glyph_move_substatus as *const () as _));
    weapon.fastshift(L2CValue::Ptr(marth_glyph_move_main_loop as *const () as _))
}

unsafe extern "C" fn marth_glyph_move_substatus(weapon: &mut L2CWeaponCommon) {
    let is_stop = StopModule::is_stop(weapon.module_accessor);
    if !is_stop {
        WorkModule::dec_int(weapon.module_accessor, WEAPON_MARTH_GLYPH_INSTANCE_WORK_ID_INT_LIFE);
    }
}

unsafe extern "C" fn marth_glyph_move_main_loop(weapon: &mut L2CWeaponCommon) -> L2CValue {
    let boma = weapon.module_accessor;
    
    // Calculate ray to check
    let pos = Vector2f { x: PostureModule::pos_x(boma), y: PostureModule::pos_y(boma) };
    let ray = Vector2f {
        x: KineticModule::get_sum_speed_x(boma, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN) * ICESHARD_SURFACE_LOOKAHEAD,
        y: KineticModule::get_sum_speed_y(boma, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN) * ICESHARD_SURFACE_LOOKAHEAD,
    };

    // Get surface from raycheck
    let surface = helper::ray_hit(helper::get_owner_boma(boma), &pos, &ray);
    
    // If surface found, kill
    if let Some(hit) = surface {
        let burst_pos = Vector3f { x: hit.x, y: hit.y, z: 0.0 };
        let burst_rot = Vector3f { x: 0.0, y: 0.0, z: 0.0 };
        EffectModule::req(boma, Hash40::new("weiss_pillar_freeze"), &burst_pos, &burst_rot, 0.6, 0, -1, false, 0);
    }
    if surface.is_some() || WorkModule::get_int(boma, WEAPON_MARTH_GLYPH_INSTANCE_WORK_ID_INT_LIFE) <= 0 {
        notify_event_msc_cmd!(weapon, Hash40::new("wn_msc_cmd_self_wn_remove"));
    }
    0.into()
}

// Find target of shard
unsafe fn find_shard_target(boma: *mut BattleObjectModuleAccessor) -> Option<(f32, f32)> {
    let owner_id = WorkModule::get_int(boma, *WEAPON_INSTANCE_WORK_ID_INT_LINK_OWNER) as u32;
    let (x, y, facing) = (PostureModule::pos_x(boma), PostureModule::pos_y(boma), PostureModule::lr(boma));
    let mut best: Option<((f32, f32), f32)> = None;
    for i in 0..lua_bind::FighterManager::total_fighter_num(singletons::FighterManager()) {
        // Exclude owner
        let id = Fighter::get_id_from_entry_id(i);
        if id == owner_id || !sv_battle_object::is_active(id) {
            continue;
        }

        // Get distance
        let f_boma = sv_battle_object::module_accessor(id);
        let dx = PostureModule::pos_x(f_boma) - x;
        let dy = PostureModule::pos_y(f_boma) + WorkModule::get_param_float(f_boma, hash40("height"), 0) / 2.0 - y;
        let distance = (dx * dx + dy * dy).sqrt();

        // Ignore if out of search range
        if distance > ICESHARD_TARGET_SEARCH_RANGE {
            continue;
        }

        // Score and take best score
        // Done to be able to put a priority on fighters the glyph is facing
        let score = if dx * facing >= 0.0 { distance } else { distance + ICESHARD_TARGET_SEARCH_RANGE };
        if best.map_or(true, |(_, best_score)| score < best_score) {
            best = Some(((dx, dy), score));
        }
    }
    best.map(|(offset, _)| offset)
}

unsafe extern "C" fn marth_glyph_move_end(weapon: &mut L2CWeaponCommon) -> L2CValue {
    EffectModule::kill_kind(weapon.module_accessor, Hash40::new("weiss_ice_shard"), true, true);
    return 0.into();
}

unsafe extern "C" fn marth_glyph_game_move(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        let (attr, sound) = if helper::get_owner_dust(agent.module_accessor) == DUST_TYPE_LIGHTNING {
            // Paralyze in lightning mode
            (Hash40::new("collision_attr_paralyze"), *COLLISION_SOUND_ATTR_ELEC)
        } else {
            (Hash40::new("collision_attr_normal"), *COLLISION_SOUND_ATTR_MAGIC)
        };
        macros::ATTACK_FP(agent, 0, 0, Hash40::new("top"), 8.0, 60, 40, 0, 20, 2.0, 0.0, 0.0, 0.0, attr, 0.0, 1.0, 1.0, false, false, 0, *ATTACK_SOUND_LEVEL_S, sound, *COLLISION_SITUATION_MASK_GA, false, *ATTACK_REGION_NONE, *COLLISION_CATEGORY_MASK_ALL, false, *COLLISION_PART_MASK_ALL, false, true, true, true, 0, false, false, *ATTACK_LR_CHECK_SPEED, false, false, false, false, false, *COLLISION_SHAPE_TYPE_SPHERE);
    }
}

unsafe extern "C" fn marth_glyph_effect_move(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        macros::EFFECT_FOLLOW(agent, Hash40::new("weiss_ice_shard"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 3.0, true);
        macros::LAST_EFFECT_SET_RATE(agent, 0.9);
    }
}

pub fn install() {
    Agent::new("marth_glyph")
        .status(Pre, WEAPON_MARTH_GLYPH_STATUS_KIND_ICESHARD, marth_glyph_move_pre)
        .status(Main, WEAPON_MARTH_GLYPH_STATUS_KIND_ICESHARD, marth_glyph_move_main)
        .status(End, WEAPON_MARTH_GLYPH_STATUS_KIND_ICESHARD, marth_glyph_move_end)
        .game_acmd("game_move", marth_glyph_game_move, Default)
        .effect_acmd("effect_move", marth_glyph_effect_move, Default)
        .install();
}
