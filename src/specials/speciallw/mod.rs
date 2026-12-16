use super::*;

// Wheel icon summoning data
const WHEEL_ICONS: [(i32, i32, &str, i32, i32); 3] = [
    (DUST_TYPE_FIRE, FIGHTER_MARTH_INSTANCE_WORK_ID_FLAG_DUST_FIRE_USABLE, "weiss_dust_fire", FIGHTER_MARTH_INSTANCE_WORK_ID_INT_WHEEL_HANDLE_FIRE, FIGHTER_MARTH_INSTANCE_WORK_ID_INT_WHEEL_GLOW_FIRE),
    (DUST_TYPE_LIGHTNING, FIGHTER_MARTH_INSTANCE_WORK_ID_FLAG_DUST_LIGHTNING_USABLE, "weiss_dust_lightning", FIGHTER_MARTH_INSTANCE_WORK_ID_INT_WHEEL_HANDLE_LIGHTNING, FIGHTER_MARTH_INSTANCE_WORK_ID_INT_WHEEL_GLOW_LIGHTNING),
    (DUST_TYPE_ICE, FIGHTER_MARTH_INSTANCE_WORK_ID_FLAG_DUST_ICE_USABLE, "weiss_dust_ice", FIGHTER_MARTH_INSTANCE_WORK_ID_INT_WHEEL_HANDLE_ICE, FIGHTER_MARTH_INSTANCE_WORK_ID_INT_WHEEL_GLOW_ICE),
];

// Ret placement given dust
unsafe fn wheel_icon_offset(boma: *mut BattleObjectModuleAccessor, dust: i32) -> (f32, f32) {
    let half_height = WorkModule::get_param_float(boma, hash40("height"), 0) / 2.0;
    match dust {
        DUST_TYPE_FIRE => (half_height + SPECIAL_LW_WHEEL_RADIUS, 0.0),
        DUST_TYPE_LIGHTNING => (half_height, SPECIAL_LW_WHEEL_RADIUS),
        _ => (half_height, -SPECIAL_LW_WHEEL_RADIUS),
    }
}

// Spawn dark glow given dust
unsafe fn spawn_wheel_glow(boma: *mut BattleObjectModuleAccessor, dust: i32) -> i32 {
    let (y, z) = wheel_icon_offset(boma, dust);
    let pos = Vector3f { x: 0.0, y, z };
    let rot = Vector3f { x: 0.0, y: 0.0, z: 0.0 };
    EffectModule::req_follow(boma, Hash40::new("weiss_aura_dark"), Hash40::new("top"), &pos, &rot, 1.5, true, 0, 0, 0, 0, 0, false, false) as i32
}

// Spawn icon given dust & whether it should be highlighted
unsafe fn spawn_wheel_icon(boma: *mut BattleObjectModuleAccessor, dust: i32, effect: &str, highlighted: bool) -> i32 {
    let (y, z) = wheel_icon_offset(boma, dust);
    let pos = Vector3f { x: 0.0, y, z };
    let rot = Vector3f { x: 0.0, y: 0.0, z: 0.0 };
    let handle = EffectModule::req_follow(boma, Hash40::new(effect), Hash40::new("top"), &pos, &rot, SPECIAL_LW_ICON_SIZE, true, 0, 0, 0, 0, 0, false, false);
    if highlighted {
        let scale = SPECIAL_LW_ICON_SIZE * SPECIAL_LW_ICON_HIGHLIGHT_SCALE;
        EffectModule::set_scale(boma, handle as u32, &Vector3f { x: scale, y: scale, z: scale });
    }
    handle as i32
}

// Redraw wheel effects if Weiss moves
pub unsafe fn wheel_follow_tick(boma: *mut BattleObjectModuleAccessor) {
    // Ret if wheel isn't open
    if !WorkModule::is_flag(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_FLAG_SPECIAL_LW_WHEEL_OPEN) {
        return;
    }

    // Ret if pos hasn't changed
    let pos = *PostureModule::pos(boma);
    if (pos.x - WorkModule::get_float(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_FLOAT_WHEEL_POS_X)).abs() < 0.001
    && (pos.y - WorkModule::get_float(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_FLOAT_WHEEL_POS_Y)).abs() < 0.001 {
        return;
    }

    // Kill effect and summon new one
    WorkModule::set_float(boma, pos.x, FIGHTER_MARTH_INSTANCE_WORK_ID_FLOAT_WHEEL_POS_X);
    WorkModule::set_float(boma, pos.y, FIGHTER_MARTH_INSTANCE_WORK_ID_FLOAT_WHEEL_POS_Y);
    let pick = WorkModule::get_int(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_INT_WHEEL_HIGHLIGHT);
    for (dust, _, effect, handle_id, _) in WHEEL_ICONS {
        if WorkModule::get_int(boma, handle_id) != 0 {
            kill_wheel_effect(boma, handle_id);
            WorkModule::set_int(boma, spawn_wheel_icon(boma, dust, effect, dust == pick), handle_id);
        }
    }
}

unsafe fn kill_wheel_effect(boma: *mut BattleObjectModuleAccessor, handle_id: i32) {
    let handle = WorkModule::get_int(boma, handle_id);
    if handle != 0 {
        EffectModule::kill(boma, handle as u32, true, true);
        WorkModule::set_int(boma, 0, handle_id);
    }
}

// Handles closing the wheel
unsafe fn close_wheel(boma: *mut BattleObjectModuleAccessor, keep: i32) {
    // Continue move as normal
    WorkModule::off_flag(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_FLAG_SPECIAL_LW_WHEEL_OPEN);
    MotionModule::set_rate(boma, 1.0);
    
    // Kill all effects except the selected one
    let mut kept = false;
    for (dust, _, effect, handle_id, glow_id) in WHEEL_ICONS {
        if dust == keep && WorkModule::get_int(boma, handle_id) != 0 {
            kept = true;
            kill_wheel_effect(boma, glow_id);
            let (y, z) = wheel_icon_offset(boma, dust);
            let base = *PostureModule::pos(boma);
            let world = Vector3f { x: base.x + z * PostureModule::lr(boma), y: base.y + y, z: base.z };
            let rot = Vector3f { x: 0.0, y: 0.0, z: 0.0 };
            let glow = EffectModule::req(boma, Hash40::new("weiss_aura_dark"), &world, &rot, 1.5, 0, -1, false, 0);
            WorkModule::set_int(boma, glow as i32, glow_id);
            continue;
        }
        kill_wheel_effect(boma, handle_id);
        kill_wheel_effect(boma, glow_id);
        EffectModule::kill_kind(boma, Hash40::new(effect), true, true);
    }
    let linger_frames = if kept { SPECIAL_LW_CHOSEN_LINGER_FRAMES } else { 0 };
    WorkModule::set_int(boma, linger_frames, FIGHTER_MARTH_INSTANCE_WORK_ID_INT_WHEEL_LINGER);
    if !kept {
        EffectModule::kill_kind(boma, Hash40::new("weiss_aura_dark"), true, true);
    }
}

// Linger chosen effect
pub unsafe fn wheel_linger_tick(boma: *mut BattleObjectModuleAccessor) {
    if WorkModule::get_int(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_INT_WHEEL_LINGER) <= 0 {
        return;
    }
    WorkModule::dec_int(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_INT_WHEEL_LINGER);
    if WorkModule::get_int(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_INT_WHEEL_LINGER) <= 0 {
        for (_, _, effect, handle_id, glow_id) in WHEEL_ICONS {
            kill_wheel_effect(boma, handle_id);
            kill_wheel_effect(boma, glow_id);
            EffectModule::kill_kind(boma, Hash40::new(effect), true, true);
        }
        EffectModule::kill_kind(boma, Hash40::new("weiss_aura_dark"), true, true);
    }
}

unsafe extern "C" fn marth_speciallw_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    if fighter.global_table[SITUATION_KIND] == *SITUATION_KIND_AIR {
        KineticModule::change_kinetic(boma, *FIGHTER_KINETIC_TYPE_AIR_STOP);
        GroundModule::correct(boma, smash::app::GroundCorrectKind(*GROUND_CORRECT_KIND_AIR));
        MotionModule::change_motion(boma, Hash40::new("special_air_lw"), 0.0, 1.0, false, 0.0, false, false);
        WorkModule::on_flag(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_FLAG_SPECIAL_AIR_LW_USED);
    } else {
        KineticModule::change_kinetic(boma, *FIGHTER_KINETIC_TYPE_GROUND_STOP);
        GroundModule::correct(boma, smash::app::GroundCorrectKind(*GROUND_CORRECT_KIND_GROUND_CLIFF_STOP));
        MotionModule::change_motion(boma, Hash40::new("special_lw"), 0.0, 1.0, false, 0.0, false, false);
    }
    fighter.sub_shift_status_main(L2CValue::Ptr(marth_speciallw_main_loop as *const () as _))
}

unsafe extern "C" fn marth_speciallw_main_loop(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    if fighter.sub_wait_ground_check_common(false.into()).get_bool()
    || fighter.sub_air_check_fall_common().get_bool() {
        return 1.into();
    }

    let is_end = MotionModule::is_end(boma);
    if is_end {
        if fighter.global_table[SITUATION_KIND] == *SITUATION_KIND_GROUND {
            fighter.change_status(FIGHTER_STATUS_KIND_WAIT.into(), false.into());
        } else {
            fighter.change_status(FIGHTER_STATUS_KIND_FALL.into(), false.into());
        }
    }

    if AttackModule::is_infliction_status(boma, *COLLISION_KIND_MASK_HIT) {
        CancelModule::enable_cancel(boma);
    }
    
    let is_changing = StatusModule::is_changing(boma);
    if is_changing || fighter.global_table[PREV_SITUATION_KIND].get_i32() != fighter.global_table[SITUATION_KIND].get_i32() {
        if fighter.global_table[SITUATION_KIND] == *SITUATION_KIND_GROUND {
            KineticModule::change_kinetic(boma, *FIGHTER_KINETIC_TYPE_GROUND_STOP);
            GroundModule::correct(boma, smash::app::GroundCorrectKind(*GROUND_CORRECT_KIND_GROUND_CLIFF_STOP_ATTACK));
            fighter.sub_fighter_cliff_check(GROUND_CLIFF_CHECK_KIND_NONE.into());
            if !WorkModule::is_flag(boma, *FIGHTER_MARTH_STATUS_SPECIAL_LW_FLAG_CONTINUE_MOT) {
                MotionModule::change_motion(boma, Hash40::new("special_lw"), 0.0, 1.0, false, 0.0, false, false);
                WorkModule::on_flag(boma, *FIGHTER_MARTH_STATUS_SPECIAL_LW_FLAG_CONTINUE_MOT)
            } else {
                MotionModule::change_motion_inherit_frame(boma, Hash40::new("special_lw"), -1.0, 1.0, 0.0, false, false);
            }
        } else {
            GroundModule::correct(boma, smash::app::GroundCorrectKind(*GROUND_CORRECT_KIND_AIR));
            fighter.sub_fighter_cliff_check(GROUND_CLIFF_CHECK_KIND_ON_DROP_BOTH_SIDES.into());
            if !WorkModule::is_flag(boma, *FIGHTER_MARTH_STATUS_SPECIAL_LW_FLAG_CONTINUE_MOT) {
                MotionModule::change_motion(boma, Hash40::new("special_air_lw"), 0.0, 1.0, false, 0.0, false, false);
                WorkModule::on_flag(boma, *FIGHTER_MARTH_STATUS_SPECIAL_LW_FLAG_CONTINUE_MOT)
            } else {
                MotionModule::change_motion_inherit_frame(boma, Hash40::new("special_air_lw"), -1.0, 1.0, 0.0, false, false);
            }
        }
    }

    //if is_changing {
        if fighter.global_table[PREV_SITUATION_KIND] == *SITUATION_KIND_AIR
        && fighter.global_table[SITUATION_KIND] == *SITUATION_KIND_GROUND {
            fighter.change_status(FIGHTER_STATUS_KIND_LANDING_FALL_SPECIAL.into(), false.into());
            return 1.into();
        }
        let status_frame = fighter.global_table[STATUS_FRAME].get_f32();
        if fighter.global_table[PREV_SITUATION_KIND] == *SITUATION_KIND_GROUND
        && fighter.global_table[SITUATION_KIND] == *SITUATION_KIND_AIR
        && status_frame > SPECIAL_LW_AIR_FALL_MIN_FRAME {
            fighter.change_status(FIGHTER_STATUS_KIND_FALL.into(), false.into());
            return 1.into();
        }
    //}

    if fighter.sub_transition_group_check_air_cliff().get_bool() {
        return 1.into();
    }

    if WorkModule::is_flag(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_FLAG_SPECIAL_LW_GLYPH_TELEPORT_END) {
        GroundModule::set_passable_check(boma, true);
        GroundModule::set_collidable(boma, true);
        JostleModule::set_status(boma, true);
        WorkModule::off_flag(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_FLAG_SPECIAL_LW_GLYPH_TELEPORT_END);
    }
    if WorkModule::is_flag(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_FLAG_SPECIAL_LW_GLYPH_TELEPORT) {
        if helper::is_exist_glyph(boma) && helper::get_glyph_type(boma) == GLYPH_TYPE_AIR {
            GroundModule::set_passable_check(boma, false);
            GroundModule::set_collidable(boma, false);
            JostleModule::set_status(boma, false);
            let pos = helper::get_glyph_position(boma);
            let new_pos = Vector3f { x: (*pos).x, y: (*pos).y - SPECIAL_LW_GLYPH_TELEPORT_DROP, z: (*pos).z };
            PostureModule::set_pos(boma, &new_pos);
            helper::kill_glyph(boma);
            helper::entry_glyph_on(boma);
            SoundModule::play_se(boma, Hash40::new("se_marth_appear01"), true, false, false, false, smash::app::enSEType(0));
        }
        WorkModule::off_flag(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_FLAG_SPECIAL_LW_GLYPH_TELEPORT);
        WorkModule::on_flag(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_FLAG_SPECIAL_LW_GLYPH_TELEPORT_END);
    }

    if fighter.global_table[SITUATION_KIND] == *SITUATION_KIND_GROUND {
        // Summon wheel
        if !WorkModule::is_flag(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_FLAG_SPECIAL_LW_WHEEL_OPEN)
        && MotionModule::frame(boma) >= SPECIAL_LW_WHEEL_FRAME {
            WorkModule::set_int(boma, 1, FIGHTER_MARTH_INSTANCE_WORK_ID_INT_WHEEL_LINGER);
            wheel_linger_tick(boma);
            WorkModule::on_flag(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_FLAG_SPECIAL_LW_WHEEL_OPEN);
            WorkModule::set_int(boma, DUST_TYPE_NORMAL, FIGHTER_MARTH_INSTANCE_WORK_ID_INT_WHEEL_HIGHLIGHT);
            MotionModule::set_rate(boma, 0.0);
            for (dust, usable_flag, effect, handle_id, glow_id) in WHEEL_ICONS {
                if !WorkModule::is_flag(boma, usable_flag) {
                    WorkModule::set_int(boma, 0, handle_id);
                    WorkModule::set_int(boma, 0, glow_id);
                    continue;
                }
                WorkModule::set_int(boma, spawn_wheel_glow(boma, dust), glow_id);
                WorkModule::set_int(boma, spawn_wheel_icon(boma, dust, effect, false), handle_id);
            }
            let pos = *PostureModule::pos(boma);
            WorkModule::set_float(boma, pos.x, FIGHTER_MARTH_INSTANCE_WORK_ID_FLOAT_WHEEL_POS_X);
            WorkModule::set_float(boma, pos.y, FIGHTER_MARTH_INSTANCE_WORK_ID_FLOAT_WHEEL_POS_Y);
        }

        // Handle selecting dust
        if WorkModule::is_flag(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_FLAG_SPECIAL_LW_WHEEL_OPEN) {
            if ControlModule::check_button_trigger(boma, *CONTROL_PAD_BUTTON_GUARD) {
                fighter.change_status(FIGHTER_STATUS_KIND_WAIT.into(), false.into());
                return 1.into();
            }
            let stick_x = ControlModule::get_stick_x(boma) * PostureModule::lr(boma);
            let stick_y = ControlModule::get_stick_y(boma);
            let mut pick = DUST_TYPE_NORMAL;
            if stick_y > STICK_THRESHOLD && WorkModule::is_flag(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_FLAG_DUST_FIRE_USABLE) {
                pick = DUST_TYPE_FIRE;
            } else if stick_x > STICK_THRESHOLD && WorkModule::is_flag(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_FLAG_DUST_LIGHTNING_USABLE) {
                pick = DUST_TYPE_LIGHTNING;
            } else if stick_x < -STICK_THRESHOLD && WorkModule::is_flag(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_FLAG_DUST_ICE_USABLE) {
                pick = DUST_TYPE_ICE;
            }
            if pick != WorkModule::get_int(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_INT_WHEEL_HIGHLIGHT) {
                WorkModule::set_int(boma, pick, FIGHTER_MARTH_INSTANCE_WORK_ID_INT_WHEEL_HIGHLIGHT);
                for (dust, _, _, handle_id, _) in WHEEL_ICONS {
                    let handle = WorkModule::get_int(boma, handle_id);
                    if handle != 0 {
                        let scale = if dust == pick { 
                            SPECIAL_LW_ICON_SIZE * SPECIAL_LW_ICON_HIGHLIGHT_SCALE
                        } else {
                            SPECIAL_LW_ICON_SIZE
                        };
                        EffectModule::set_scale(boma, handle as u32, &Vector3f { x: scale, y: scale, z: scale });
                    }
                }
            }
            if !ControlModule::check_button_on(boma, *CONTROL_PAD_BUTTON_SPECIAL) {
                WorkModule::set_flag(boma, pick != WorkModule::get_int(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_INT_SELECTED_DUST_TYPE), FIGHTER_MARTH_INSTANCE_WORK_ID_FLAG_SPECIAL_LW_DUST_CHANGED);
                WorkModule::set_int(boma, pick, FIGHTER_MARTH_INSTANCE_WORK_ID_INT_SELECTED_DUST_TYPE);
                close_wheel(boma, pick);
                fighter.change_status(FIGHTER_MARTH_STATUS_KIND_SPECIAL_LW_HIT.into(), true.into());
                return 1.into();
            }
        }
    }

    0.into()
}

unsafe extern "C" fn marth_speciallw_pre(fighter: &mut L2CFighterCommon) -> L2CValue {
    StatusModule::init_settings(
        fighter.module_accessor, 
        smash::app::SituationKind(*SITUATION_KIND_NONE),  
        *FIGHTER_KINETIC_TYPE_UNIQ, 
        GROUND_CORRECT_KIND_KEEP.into(), 
        smash::app::GroundCliffCheckKind(*GROUND_CLIFF_CHECK_KIND_NONE), 
        true, 
        FIGHTER_STATUS_WORK_KEEP_FLAG_NONE_FLAG.into(), 
        *FIGHTER_STATUS_WORK_KEEP_FLAG_NONE_INT, 
        FIGHTER_STATUS_WORK_KEEP_FLAG_NONE_FLOAT.into(), 
        0
    );
    FighterStatusModuleImpl::set_fighter_status_data(
        fighter.module_accessor, 
        false, 
        *FIGHTER_TREADED_KIND_NO_REAC, 
        false, 
        false, 
        false, 
        (*FIGHTER_LOG_MASK_FLAG_ATTACK_KIND_SPECIAL_LW | *FIGHTER_LOG_MASK_FLAG_ACTION_TRIGGER_ON) as u64, 
        0, 
        0,
        0
    );
    return 0.into();
}

unsafe extern "C" fn marth_speciallw_end(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    GroundModule::set_passable_check(boma, true);
    GroundModule::set_collidable(boma, true);
    JostleModule::set_status(boma, true);
    WorkModule::off_flag(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_FLAG_SPECIAL_LW_GLYPH_TELEPORT);

    // Clear wheel
    if WorkModule::is_flag(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_FLAG_SPECIAL_LW_WHEEL_OPEN) {
        close_wheel(boma, DUST_TYPE_NORMAL);
    }
    0.into()
}

unsafe extern "C" fn marth_game_speciallw(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 6.0);
    macros::FT_MOTION_RATE(agent, 3.0);
}

unsafe extern "C" fn marth_game_speciallwhit(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 5.0);
    if macros::is_excute(agent) {
        macros::ATTACK(agent, 0, 0, Hash40::new("sword1"), 8.0, 361, 60, 0, 90, 5.5, 1.5, 0.0, 1.5, None, None, None, 1.4, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_SWORD);
        macros::ATTACK(agent, 1, 0, Hash40::new("armr"), 8.0, 361, 60, 0, 90, 5.5, 0.0, 1.0, 0.0, None, None, None, 1.4, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_SWORD);
        macros::ATTACK(agent, 2, 0, Hash40::new("claviclel"), 8.0, 361, 60, 0, 90, 5.5, 0.0, 1.0, 0.0, None, None, None, 1.4, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_SWORD);
        macros::ATTACK(agent, 3, 0, Hash40::new("sword1"), 8.0, 361, 60, 0, 90, 5.5, 1.5, 0.0, 6.5, None, None, None, 1.4, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_SWORD);
        AttackModule::set_force_reaction(agent.module_accessor, 0, true, false);
        AttackModule::set_force_reaction(agent.module_accessor, 1, true, false);
        AttackModule::set_force_reaction(agent.module_accessor, 2, true, false);
        AttackModule::set_force_reaction(agent.module_accessor, 3, true, false);
    }
    frame(agent.lua_state_agent, 8.0);
    if macros::is_excute(agent) {
        AttackModule::clear_all(agent.module_accessor);
    }
}

unsafe extern "C" fn marth_game_specialairlw(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        WorkModule::on_flag(agent.module_accessor, *FIGHTER_STATUS_ATTACK_AIR_FLAG_LANDING_CLEAR_SPEED);
        WorkModule::on_flag(agent.module_accessor, *FIGHTER_INSTANCE_WORK_ID_FLAG_NO_SPEED_OPERATION_CHK);
        macros::SET_SPEED_EX(agent, 0, 0.5, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
        WorkModule::off_flag(agent.module_accessor, *FIGHTER_INSTANCE_WORK_ID_FLAG_NO_SPEED_OPERATION_CHK);
        KineticModule::suspend_energy(agent.module_accessor, *FIGHTER_KINETIC_ENERGY_ID_CONTROL);
        WorkModule::on_flag(agent.module_accessor, *FIGHTER_STATUS_WORK_ID_FLAG_RESERVE_GRAVITY_STABLE_UNABLE);
    }
    frame(agent.lua_state_agent, 14.0);
    if macros::is_excute(agent) {
        WorkModule::on_flag(agent.module_accessor, FIGHTER_MARTH_INSTANCE_WORK_ID_FLAG_SPECIAL_LW_GLYPH_TELEPORT);
        WorkModule::on_flag(agent.module_accessor, *FIGHTER_INSTANCE_WORK_ID_FLAG_NO_SPEED_OPERATION_CHK);
        macros::SET_SPEED_EX(agent, 1, -5, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
        WorkModule::off_flag(agent.module_accessor, *FIGHTER_INSTANCE_WORK_ID_FLAG_NO_SPEED_OPERATION_CHK);
        macros::ATTACK(agent, 0, 0, Hash40::new("footl"), 10.0, 278, 75, 0, 25, 6.3, 0.0, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_A, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_sting"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
        macros::ATTACK(agent, 1, 0, Hash40::new("kneel"), 10.0, 278, 75, 0, 25, 5.2, 0.0, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_A, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_sting"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
        macros::ATTACK(agent, 2, 0, Hash40::new("footl"), 8.0, 80, 60, 0, 35, 6.3, 0.0, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_G, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_sting"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
        macros::ATTACK(agent, 3, 0, Hash40::new("kneel"), 8.0, 80, 60, 0, 35, 5.2, 0.0, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_G, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_sting"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
    }
    frame(agent.lua_state_agent, 50.0);
    if macros::is_excute(agent) {
        AttackModule::clear_all(agent.module_accessor);
    }
    frame(agent.lua_state_agent, 61.0);
    if macros::is_excute(agent) {
        WorkModule::off_flag(agent.module_accessor, *FIGHTER_STATUS_WORK_ID_FLAG_RESERVE_GRAVITY_STABLE_UNABLE);
        KineticModule::resume_energy(agent.module_accessor, *FIGHTER_KINETIC_ENERGY_ID_CONTROL);
    }
}

unsafe extern "C" fn marth_effect_specialairlw(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 16.0);
    if macros::is_excute(agent) {
        macros::EFFECT_FOLLOW(agent, Hash40::new("weiss_dive"), Hash40::new("top"), 0, 0, 0, 80, 0, 0, 0.9, true);
    }
    frame(agent.lua_state_agent, 50.0);
    if macros::is_excute(agent) {
        macros::EFFECT_OFF_KIND(agent, Hash40::new("weiss_dive"), false, true);
    }
}

unsafe extern "C" fn marth_speciallw_hit_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    if fighter.global_table[SITUATION_KIND] == *SITUATION_KIND_AIR {
        KineticModule::change_kinetic(boma, *FIGHTER_KINETIC_TYPE_AIR_STOP);
        GroundModule::correct(boma, smash::app::GroundCorrectKind(*GROUND_CORRECT_KIND_AIR));
        MotionModule::change_motion(boma, Hash40::new("special_air_lw_hit"), 0.0, 1.0, false, 0.0, false, false);
    } else {
        KineticModule::change_kinetic(boma, *FIGHTER_KINETIC_TYPE_GROUND_STOP);
        GroundModule::correct(boma, smash::app::GroundCorrectKind(*GROUND_CORRECT_KIND_GROUND_CLIFF_STOP));
        MotionModule::change_motion(boma, Hash40::new("special_lw_hit"), 0.0, 1.0, false, 0.0, false, false);
    }
    if fighter.global_table[SITUATION_KIND] == *SITUATION_KIND_AIR
    || WorkModule::is_flag(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_FLAG_SPECIAL_LW_DUST_CHANGED) {
        helper::entry_glyph_on(boma);
        macros::EFFECT(fighter, Hash40::new("marth_entry"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
    }
    WorkModule::off_flag(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_FLAG_SPECIAL_LW_DUST_CHANGED);
    let selected_dust = WorkModule::get_int(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_INT_SELECTED_DUST_TYPE);
    if selected_dust == DUST_TYPE_NORMAL {
        WorkModule::set_float(boma, DUST_NONE_COLOR_R, FIGHTER_MARTH_INSTANCE_WORK_ID_FLOAT_DUST_EFFECT_R);
        WorkModule::set_float(boma, DUST_NONE_COLOR_G, FIGHTER_MARTH_INSTANCE_WORK_ID_FLOAT_DUST_EFFECT_G);
        WorkModule::set_float(boma, DUST_NONE_COLOR_B, FIGHTER_MARTH_INSTANCE_WORK_ID_FLOAT_DUST_EFFECT_B);
        WorkModule::set_float(boma, DUST_PERCENT_AT_SELECTION_NONE, FIGHTER_MARTH_INSTANCE_WORK_ID_FLOAT_PERCENTAGE_AT_SELECTION);
    } else if selected_dust == DUST_TYPE_FIRE {
        WorkModule::set_float(boma, DUST_FIRE_COLOR_R, FIGHTER_MARTH_INSTANCE_WORK_ID_FLOAT_DUST_EFFECT_R);
        WorkModule::set_float(boma, DUST_FIRE_COLOR_G, FIGHTER_MARTH_INSTANCE_WORK_ID_FLOAT_DUST_EFFECT_G);
        WorkModule::set_float(boma, DUST_FIRE_COLOR_B, FIGHTER_MARTH_INSTANCE_WORK_ID_FLOAT_DUST_EFFECT_B);
        WorkModule::set_float(boma, DamageModule::damage(boma, 0), FIGHTER_MARTH_INSTANCE_WORK_ID_FLOAT_PERCENTAGE_AT_SELECTION);
        WorkModule::off_flag(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_FLAG_DUST_FIRE_USABLE);
    } else if selected_dust == DUST_TYPE_LIGHTNING {
        WorkModule::set_float(boma, DUST_LIGHTNING_COLOR_R, FIGHTER_MARTH_INSTANCE_WORK_ID_FLOAT_DUST_EFFECT_R);
        WorkModule::set_float(boma, DUST_LIGHTNING_COLOR_G, FIGHTER_MARTH_INSTANCE_WORK_ID_FLOAT_DUST_EFFECT_G);
        WorkModule::set_float(boma, DUST_LIGHTNING_COLOR_B, FIGHTER_MARTH_INSTANCE_WORK_ID_FLOAT_DUST_EFFECT_B);
        WorkModule::set_float(boma, DamageModule::damage(boma, 0), FIGHTER_MARTH_INSTANCE_WORK_ID_FLOAT_PERCENTAGE_AT_SELECTION);
        WorkModule::off_flag(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_FLAG_DUST_LIGHTNING_USABLE);
    } else if selected_dust == DUST_TYPE_ICE {
        WorkModule::set_float(boma, DUST_ICE_COLOR_R, FIGHTER_MARTH_INSTANCE_WORK_ID_FLOAT_DUST_EFFECT_R);
        WorkModule::set_float(boma, DUST_ICE_COLOR_G, FIGHTER_MARTH_INSTANCE_WORK_ID_FLOAT_DUST_EFFECT_G);
        WorkModule::set_float(boma, DUST_ICE_COLOR_B, FIGHTER_MARTH_INSTANCE_WORK_ID_FLOAT_DUST_EFFECT_B);
        WorkModule::set_float(boma, DamageModule::damage(boma, 0), FIGHTER_MARTH_INSTANCE_WORK_ID_FLOAT_PERCENTAGE_AT_SELECTION);
        WorkModule::off_flag(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_FLAG_DUST_ICE_USABLE);
    }
    
    smashline::original_status(Main, fighter, *FIGHTER_MARTH_STATUS_KIND_SPECIAL_LW_HIT)(fighter)
}

unsafe extern "C" fn marth_sound_speciallw(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 5.0);
    if macros::is_excute(agent) {
        macros::PLAY_SE(agent, Hash40::new("se_common_wallhit"));
    }
}

unsafe extern "C" fn marth_sound_specialairlw(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 11.0);
    if macros::is_excute(agent) {
        macros::PLAY_SE(agent, Hash40::new("se_common_sword_swing_m"));
    }
    frame(agent.lua_state_agent, 14.0);
    if macros::is_excute(agent) {
        macros::PLAY_SE(agent, Hash40::new("vc_marth_attack03"));
        macros::PLAY_SE(agent, Hash40::new("se_marth_special_h01"));
    }
}

pub fn install() {
    Agent::new("marth")
        .set_costume(marked_costumes())
        .status(Main, *FIGHTER_STATUS_KIND_SPECIAL_LW, marth_speciallw_main)
        .status(Pre, *FIGHTER_STATUS_KIND_SPECIAL_LW, marth_speciallw_pre)
        .status(End, *FIGHTER_STATUS_KIND_SPECIAL_LW, marth_speciallw_end)
        .game_acmd("game_speciallw", marth_game_speciallw, Default)
        .game_acmd("game_speciallwhit", marth_game_speciallwhit, Default)
        .game_acmd("game_specialairlw", marth_game_specialairlw, Default)
        .effect_acmd("effect_specialairlw", marth_effect_specialairlw, Default)
        .status(Main, *FIGHTER_MARTH_STATUS_KIND_SPECIAL_LW_HIT, marth_speciallw_hit_main)
        .sound_acmd("sound_speciallw", marth_sound_speciallw, Default)
        .sound_acmd("sound_specialairlw", marth_sound_specialairlw, Default)
        .install();
}
