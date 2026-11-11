use super::*;

// STATUS
unsafe extern "C" fn marth_specials_pre(fighter: &mut L2CFighterCommon) -> L2CValue {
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
        (*FIGHTER_LOG_MASK_FLAG_ATTACK_KIND_SPECIAL_S | *FIGHTER_LOG_MASK_FLAG_ACTION_CATEGORY_ATTACK | *FIGHTER_LOG_MASK_FLAG_ACTION_TRIGGER_ON) as u64,
        FIGHTER_STATUS_ATTR_START_TURN.into(),
        FIGHTER_POWER_UP_ATTACK_BIT_SPECIAL_S.into(),
        0
    );
    0.into()
}

unsafe extern "C" fn marth_specials_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    PostureModule::set_stick_lr(boma, 0.0);
    PostureModule::update_rot_y_lr(boma);
    WorkModule::off_flag(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_FLAG_SPECIAL_S_FLOOR);
    WorkModule::off_flag(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_FLAG_SPECIAL_S_CHARGE_DONE);
    WorkModule::off_flag(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_FLAG_SPECIAL_S_MOTION_SET);
    fighter.sub_shift_status_main(L2CValue::Ptr(marth_specials_main_loop as *const () as _))
}

unsafe extern "C" fn marth_specials_main_loop(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    if fighter.sub_wait_ground_check_common(false.into()).get_bool()
    || fighter.sub_air_check_fall_common().get_bool() {
        return 1.into();
    }

    // Trans on end
    if MotionModule::is_end(boma) {
        if fighter.global_table[SITUATION_KIND] == *SITUATION_KIND_GROUND {
            fighter.change_status(FIGHTER_STATUS_KIND_WAIT.into(), false.into());
        } else {
            fighter.change_status(FIGHTER_STATUS_KIND_FALL.into(), false.into());
        }
        return 1.into();
    }

    // Motion
    let is_changing = StatusModule::is_changing(boma);
    if is_changing || fighter.global_table[PREV_SITUATION_KIND].get_i32() != fighter.global_table[SITUATION_KIND].get_i32() {
        let motion_set = WorkModule::is_flag(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_FLAG_SPECIAL_S_MOTION_SET);
        if fighter.global_table[SITUATION_KIND] == *SITUATION_KIND_GROUND {
            KineticModule::change_kinetic(boma, *FIGHTER_KINETIC_TYPE_MOTION);
            GroundModule::correct(boma, smash::app::GroundCorrectKind(*GROUND_CORRECT_KIND_GROUND_CLIFF_STOP_ATTACK));
            fighter.sub_fighter_cliff_check(GROUND_CLIFF_CHECK_KIND_NONE.into());
            if !motion_set {
                MotionModule::change_motion(boma, Hash40::new("special_s1"), 0.0, 1.0, false, 0.0, false, false);
            } else {
                MotionModule::change_motion_inherit_frame(boma, Hash40::new("special_s1"), -1.0, 1.0, 0.0, false, false);
            }
        } else {
            KineticModule::change_kinetic(boma, *FIGHTER_KINETIC_TYPE_MOTION_FALL);
            GroundModule::correct(boma, smash::app::GroundCorrectKind(*GROUND_CORRECT_KIND_AIR));
            fighter.sub_fighter_cliff_check(GROUND_CLIFF_CHECK_KIND_ON_DROP_BOTH_SIDES.into());
            if !motion_set {
                MotionModule::change_motion(boma, Hash40::new("special_air_s1"), 0.0, 1.0, false, 0.0, false, false);
            } else {
                MotionModule::change_motion_inherit_frame(boma, Hash40::new("special_air_s1"), -1.0, 1.0, 0.0, false, false);
            }
        }
        WorkModule::on_flag(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_FLAG_SPECIAL_S_MOTION_SET);
    }

    // Charge to get a floor glyph
    if !WorkModule::is_flag(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_FLAG_SPECIAL_S_CHARGE_DONE) {
        if fighter.global_table[SITUATION_KIND] == *SITUATION_KIND_GROUND
        && ControlModule::check_button_on(boma, *CONTROL_PAD_BUTTON_SPECIAL) && !helper::is_exist_glyph(boma) {
            if MotionModule::frame(boma) >= SPECIAL_S_CHARGE_FRAME {
                WorkModule::on_flag(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_FLAG_SPECIAL_S_FLOOR);
                WorkModule::on_flag(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_FLAG_SPECIAL_S_CHARGE_DONE);
                MotionModule::set_rate(boma, 1.0);
            } else {
                MotionModule::set_rate(boma, 0.3);
            }
        } else {
            WorkModule::on_flag(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_FLAG_SPECIAL_S_CHARGE_DONE);
            MotionModule::set_rate(boma, 1.0);
        }
    }

    if fighter.sub_transition_group_check_air_cliff().get_bool() {
        return 1.into();
    }
    0.into()
}

unsafe extern "C" fn marth_specials_end(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    MotionModule::set_rate(boma, 1.0);
    WorkModule::off_flag(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_FLAG_SPECIAL_S_FLOOR);
    WorkModule::off_flag(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_FLAG_SPECIAL_S_CHARGE_DONE);
    0.into()
}

// ACMD
unsafe extern "C" fn marth_game_specials1(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 9.0);
    if macros::is_excute(agent) {
        macros::ATTACK(agent, 0, 0, Hash40::new("top"), 8.0, 45, 70, 0, 55, 6.5, 0.0, 9.0, 13.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_CUTUP, *ATTACK_REGION_SWORD);
        macros::ATTACK(agent, 1, 0, Hash40::new("top"), 8.0, 45, 70, 0, 55, 5.5, 0.0, 9.0, 16.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_CUTUP, *ATTACK_REGION_SWORD);
        macros::ATTACK(agent, 2, 0, Hash40::new("top"), 8.0, 45, 70, 0, 55, 5.5, 0.0, 9.0, 8.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_CUTUP, *ATTACK_REGION_SWORD);
    }
    frame(agent.lua_state_agent, 10.0);
    if macros::is_excute(agent) {
        let boma = agent.module_accessor;
        if !helper::is_exist_glyph(boma) {
            // Spawn air or floor glyph
            let glyph_type = if WorkModule::is_flag(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_FLAG_SPECIAL_S_FLOOR) { GLYPH_TYPE_FLOOR } else { GLYPH_TYPE_AIR };
            helper::spawn_glyph(boma, glyph_type);
        } else {
            // Spawn iceshard, burst, or pillar
            let status = if WorkModule::get_int(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_INT_SELECTED_DUST_TYPE) == DUST_TYPE_FIRE {
                WEAPON_MARTH_ICESHARD_STATUS_KIND_BURST
            } else if helper::get_glyph_type(boma) == GLYPH_TYPE_FLOOR {
                WEAPON_MARTH_ICESHARD_STATUS_KIND_PILLAR
            } else {
                WEAPON_MARTH_ICESHARD_STATUS_KIND_MOVE
            };
            helper::change_status_glyph(boma, status);
        }
    }
    frame(agent.lua_state_agent, 13.0);
    if macros::is_excute(agent) {
        AttackModule::clear_all(agent.module_accessor);
    }
}

unsafe extern "C" fn marth_effect_specials1(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 8.0);
    if macros::is_excute(agent) {
        macros::EFFECT_FOLLOW(agent, Hash40::new("marth_sword_blue"), Hash40::new("haver"), 0, 0, 0, 0, 0, 0, 1, true);
    }
    frame(agent.lua_state_agent, 9.0);
    if macros::is_excute(agent) {
        macros::EFFECT_FOLLOW(agent, Hash40::new("marth_mc_1"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, true);
        EffectModule::set_disable_render_offset_last(agent.module_accessor);
    }
    frame(agent.lua_state_agent, 11.0);
    if macros::is_excute(agent) {
        macros::EFFECT_OFF_KIND(agent, Hash40::new("marth_sword_blue"), false, true);
    }
}

pub fn install() {
    Agent::new("marth")
        .set_costume(marked_costumes())
        .status(Pre, *FIGHTER_STATUS_KIND_SPECIAL_S, marth_specials_pre)
        .status(Main, *FIGHTER_STATUS_KIND_SPECIAL_S, marth_specials_main)
        .status(End, *FIGHTER_STATUS_KIND_SPECIAL_S, marth_specials_end)
        .game_acmd("game_specials1", marth_game_specials1, Default)
        .game_acmd("game_specialairs1", marth_game_specials1, Default)
        .effect_acmd("effect_specials1", marth_effect_specials1, Default)
        .effect_acmd("effect_specialairs1", marth_effect_specials1, Default)
        .install();
}
