use super::*;

// STATUS
unsafe extern "C" fn marth_specialhi_pre(fighter: &mut L2CFighterCommon) -> L2CValue {
    StatusModule::init_settings(
        fighter.module_accessor,
        smash::app::SituationKind(*SITUATION_KIND_AIR),
        *FIGHTER_KINETIC_TYPE_MOTION_AIR,
        GROUND_CORRECT_KIND_AIR.into(),
        smash::app::GroundCliffCheckKind(*GROUND_CLIFF_CHECK_KIND_ON_DROP_BOTH_SIDES),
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
        (*FIGHTER_LOG_MASK_FLAG_ATTACK_KIND_SPECIAL_HI | *FIGHTER_LOG_MASK_FLAG_ACTION_CATEGORY_ATTACK | *FIGHTER_LOG_MASK_FLAG_ACTION_TRIGGER_ON) as u64,
        FIGHTER_STATUS_ATTR_START_TURN.into(),
        FIGHTER_POWER_UP_ATTACK_BIT_SPECIAL_HI.into(),
        0
    );
    0.into()
}

unsafe extern "C" fn marth_specialhi_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;

    // Set lr & aerial
    PostureModule::set_stick_lr(boma, 0.0);
    PostureModule::update_rot_y_lr(boma);
    if StatusModule::situation_kind(boma) == *SITUATION_KIND_GROUND {
        StatusModule::set_situation_kind(boma, smash::app::SituationKind(*SITUATION_KIND_AIR), true);
    }
    GroundModule::correct(boma, smash::app::GroundCorrectKind(*GROUND_CORRECT_KIND_AIR));
    fighter.sub_fighter_cliff_check(GROUND_CLIFF_CHECK_KIND_ON_DROP_BOTH_SIDES.into());
    WorkModule::enable_transition_term_group(boma, *FIGHTER_STATUS_TRANSITION_GROUP_CHK_AIR_CLIFF);

    // Set speed
    KineticModule::change_kinetic(boma, *FIGHTER_KINETIC_TYPE_MOTION_AIR);
    KineticModule::unable_energy(boma, *FIGHTER_KINETIC_ENERGY_ID_GRAVITY);
    sv_kinetic_energy!(set_speed, fighter, *FIGHTER_KINETIC_ENERGY_ID_MOTION, 0.0, 0.0);
    WorkModule::set_float(boma, SPECIAL_HI_ANGLE, FIGHTER_MARTH_INSTANCE_WORK_ID_FLOAT_SPECIAL_HI_ANGLE);
    WorkModule::set_float(boma, 0.0, FIGHTER_MARTH_INSTANCE_WORK_ID_FLOAT_SPECIAL_HI_TILT);

    // Motion
    MotionModule::change_motion(boma, Hash40::new("special_hi"), 0.0, 1.0, false, 0.0, false, false);
    MotionModule::set_rate(boma, MotionModule::end_frame(boma) / SPECIAL_HI_STARTUP_FRAMES);

    fighter.sub_shift_status_main(L2CValue::Ptr(marth_specialhi_main_loop as *const () as _))
}

unsafe extern "C" fn marth_specialhi_main_loop(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    let status_frame = fighter.global_table[STATUS_FRAME].get_f32();
    let travel_end = SPECIAL_HI_STARTUP_FRAMES + SPECIAL_HI_TRAVEL_FRAMES;

    // After teleporting, re-enable collision
    let teleport_end = WorkModule::is_flag(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_FLAG_SPECIAL_HI_GLYPH_TELEPORT_END);
    if teleport_end {
        GroundModule::set_passable_check(boma, true);
        GroundModule::set_collidable(boma, true);
        WorkModule::off_flag(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_FLAG_SPECIAL_HI_GLYPH_TELEPORT_END);
    }

    // ret on trans cliff
    if !teleport_end && fighter.sub_transition_group_check_air_cliff().get_bool() {
        return 1.into();
    }
    // ret during hitlag
    if StopModule::is_stop(boma) {
        return 0.into();
    }

    // Set angle on startup
    if status_frame < SPECIAL_HI_STARTUP_FRAMES {
        let stick = ControlModule::get_stick_x(boma) * PostureModule::lr(boma);
        if stick.abs() > SPECIAL_HI_STICK_DEADZONE {
            let bend = (stick.abs() - SPECIAL_HI_STICK_DEADZONE) / (1.0 - SPECIAL_HI_STICK_DEADZONE) * SPECIAL_HI_STICK_ANGLE;
            let bent_angle = SPECIAL_HI_ANGLE - bend * stick.signum();
            let current = WorkModule::get_float(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_FLOAT_SPECIAL_HI_ANGLE);
            if (bent_angle - SPECIAL_HI_ANGLE).abs() > (current - SPECIAL_HI_ANGLE).abs() {
                WorkModule::set_float(boma, bent_angle, FIGHTER_MARTH_INSTANCE_WORK_ID_FLOAT_SPECIAL_HI_ANGLE);
            }
        }
    }
    let angle_deg = WorkModule::get_float(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_FLOAT_SPECIAL_HI_ANGLE);
    let angle = angle_deg.to_radians();

    // Scoop hitbox
    if status_frame == 3.0 {
        macros::ATTACK(fighter, 0, 0, Hash40::new("top"), 3.0, 95, 100, 55, 0, 6.0, 0.0, 9.0, 6.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_sting"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_CUTUP, *ATTACK_REGION_SWORD);
        macros::ATTACK(fighter, 1, 0, Hash40::new("sword1"), 3.0, 95, 100, 55, 0, 4.0, 0.0, 0.0, 0.0, Some(0.0), Some(0.0), Some(8.0), 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_sting"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_CUTUP, *ATTACK_REGION_SWORD);
    }

    // Apply energy per-phase
    let (speed, tilt) = if status_frame < SPECIAL_HI_STARTUP_FRAMES {
        (0.0, 0.0)
    } else if status_frame < travel_end {
        let travel_t = ((status_frame - SPECIAL_HI_STARTUP_FRAMES) / (SPECIAL_HI_TRAVEL_FRAMES - 1.0)).clamp(0.0, 1.0);
        (SPECIAL_HI_SPEED_START + (SPECIAL_HI_SPEED_END - SPECIAL_HI_SPEED_START) * travel_t, angle_deg)
    } else {
        let end_t = ((status_frame - travel_end) / SPECIAL_HI_END_FRAMES).clamp(0.0, 1.0);
        (SPECIAL_HI_SPEED_END * (1.0 - end_t), angle_deg * (1.0 - end_t))
    };
    sv_kinetic_energy!(set_speed, fighter, *FIGHTER_KINETIC_ENERGY_ID_MOTION, angle.cos() * speed * PostureModule::lr(boma), angle.sin() * speed);
    WorkModule::set_float(boma, tilt, FIGHTER_MARTH_INSTANCE_WORK_ID_FLOAT_SPECIAL_HI_TILT);

    // Lunge
    if status_frame == SPECIAL_HI_STARTUP_FRAMES {
        // Teleport to glyph if exists
        if helper::is_exist_glyph(boma) && helper::get_glyph_type(boma) == GLYPH_TYPE_FLOOR {
            // Clear hitboxes to stop interpolation!!!
            AttackModule::clear_all(boma);
            GroundModule::set_passable_check(boma, false);
            GroundModule::set_collidable(boma, false);
            JostleModule::set_status(boma, false);

            // Teleport
            let pos = helper::get_glyph_position(boma);
            let new_pos = Vector3f { x: (*pos).x, y: (*pos).y, z: (*pos).z };
            PostureModule::set_pos(boma, &new_pos);
            helper::kill_glyph(boma);
            WorkModule::on_flag(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_FLAG_SPECIAL_HI_GLYPH_TELEPORT_END);
        }
        // Lunge motion
        MotionModule::change_motion(boma, Hash40::new("special_air_hi"), 0.0, 1.0, false, 0.0, false, false);
        MotionModule::set_rate(boma, MotionModule::end_frame(boma) / SPECIAL_HI_TRAVEL_FRAMES);

        // Effects
        let streak_pos = Vector3f { x: 0.0, y: 7.0 + 11.0 * angle.sin(), z: 11.0 * angle.cos() };
        let streak_rot = Vector3f { x: 90.0 - angle_deg, y: 0.0, z: 0.0 };
        let lance_rot = Vector3f { x: -angle_deg, y: 0.0, z: 0.0 };
        EffectModule::req_follow(boma, Hash40::new("weiss_rush"), Hash40::new("top"), &streak_pos, &streak_rot, 1.0, true, 0, 0, 0, 0, 0, false, false);
        EffectModule::req_follow(boma, Hash40::new("weiss_lance_attack"), Hash40::new("top"), &streak_pos, &lance_rot, 1.0, true, 0, 0, 0, 0, 0, false, false);

    }

    // Hitboxes
    if status_frame == SPECIAL_HI_STARTUP_FRAMES {
        AttackModule::clear_all(boma);
        macros::ATTACK(fighter, 0, 0, Hash40::new("sword1"), 12.0, 75, 82, 0, 65, 4.0, 0.0, 0.0, 0.0, Some(0.0), Some(0.0), Some(8.2), 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_sting"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_CUTUP, *ATTACK_REGION_SWORD);
        macros::ATTACK(fighter, 1, 0, Hash40::new("top"), 12.0, 75, 82, 0, 65, 4.5, 0.0, 7.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_sting"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_CUTUP, *ATTACK_REGION_SWORD);
    } else if status_frame > SPECIAL_HI_STARTUP_FRAMES 
    && status_frame < travel_end
    && (status_frame - SPECIAL_HI_STARTUP_FRAMES) % SPECIAL_HI_HIT_STAGE_FRAMES == 0.0 {
        let travel_t = ((status_frame - SPECIAL_HI_STARTUP_FRAMES) / (SPECIAL_HI_TRAVEL_FRAMES - 1.0)).clamp(0.0, 1.0);
        let damage = 12.0 * (1.0 - SPECIAL_HI_HIT_DECAY * travel_t);
        AttackModule::set_power(boma, 0, damage, false);
        AttackModule::set_power(boma, 1, damage, false);
    }

    // Wind-down
    if status_frame == travel_end {
        AttackModule::clear_all(boma);
        MotionModule::change_motion(boma, Hash40::new("special_hi_end"), 0.0, 1.0, false, 0.0, false, false);
        MotionModule::set_rate(boma, SPECIAL_HI_END_ANIM_FRAMES / SPECIAL_HI_END_FRAMES);
        KineticModule::enable_energy(boma, *FIGHTER_KINETIC_ENERGY_ID_GRAVITY);
        sv_kinetic_energy!(set_speed, fighter, *FIGHTER_KINETIC_ENERGY_ID_GRAVITY, 0.0, 0.0);
        EffectModule::kill_kind(boma, Hash40::new("weiss_rush"), false, true);
    }

    // Trans to special fall at end
    if status_frame >= travel_end + SPECIAL_HI_END_FRAMES {
        sv_kinetic_energy!(set_speed, fighter, *FIGHTER_KINETIC_ENERGY_ID_MOTION, 0.0, 0.0);
        fighter.change_status(FIGHTER_STATUS_KIND_FALL_SPECIAL.into(), false.into());
        return 1.into();
    }
    0.into()
}

unsafe extern "C" fn marth_specialhi_end(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    GroundModule::set_passable_check(boma, true);
    GroundModule::set_collidable(boma, true);
    JostleModule::set_status(boma, true);
    WorkModule::off_flag(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_FLAG_SPECIAL_HI_GLYPH_TELEPORT_END);
    AttackModule::clear_all(boma);
    KineticModule::enable_energy(boma, *FIGHTER_KINETIC_ENERGY_ID_GRAVITY);
    MotionModule::set_rate(boma, 1.0);
    helper::apply_body_tilt(boma, 0.0);
    EffectModule::kill_kind(boma, Hash40::new("weiss_rush_start"), false, true);
    EffectModule::kill_kind(boma, Hash40::new("weiss_rush"), false, true);
    0.into()
}

unsafe extern "C" fn marth_specialhi_init(_fighter: &mut L2CFighterCommon) -> L2CValue {
    0.into()
}

unsafe extern "C" fn marth_specialhi_exec(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    helper::apply_body_tilt(boma, WorkModule::get_float(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_FLOAT_SPECIAL_HI_TILT));
    smashline::original_status(Exec, fighter, *FIGHTER_STATUS_KIND_SPECIAL_HI)(fighter)
}

unsafe extern "C" fn marth_specialhi_exec_stop(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    helper::apply_body_tilt(boma, WorkModule::get_float(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_FLOAT_SPECIAL_HI_TILT));
    0.into()
}

// ACMD
unsafe extern "C" fn marth_game_specialhi(_agent: &mut L2CAgentBase) {}

unsafe extern "C" fn marth_effect_specialhi(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 1.0);
    if macros::is_excute(agent) {
        macros::EFFECT_FOLLOW(agent, Hash40::new("weiss_rush_start"), Hash40::new("top"), 0, 7, 0, 0, 0, 0, 1.0, true);
    }
}

unsafe extern "C" fn marth_effect_specialairhi(_agent: &mut L2CAgentBase) {}

unsafe extern "C" fn marth_specialhiend_stub(_agent: &mut L2CAgentBase) {}

unsafe extern "C" fn marth_sound_specialhi(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 1.0);
    if macros::is_excute(agent) {
        macros::PLAY_SE(agent, Hash40::new("se_common_smash_start_02"));
    }
}

unsafe extern "C" fn marth_sound_specialairhi(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 1.0);
    if macros::is_excute(agent) {
        macros::PLAY_SEQUENCE(agent, Hash40::new("seq_marth_rnd_attack"));
        macros::PLAY_SE(agent, Hash40::new("se_common_sword_swing_l"));
    }
}

unsafe extern "C" fn marth_expression_specialhi(_agent: &mut L2CAgentBase) {}

pub fn install() {
    Agent::new("marth")
        .set_costume(marked_costumes())
        .status(Init, *FIGHTER_STATUS_KIND_SPECIAL_HI, marth_specialhi_init)
        .status(Pre, *FIGHTER_STATUS_KIND_SPECIAL_HI, marth_specialhi_pre)
        .status(Main, *FIGHTER_STATUS_KIND_SPECIAL_HI, marth_specialhi_main)
        .status(End, *FIGHTER_STATUS_KIND_SPECIAL_HI, marth_specialhi_end)
        .status(Exec, *FIGHTER_STATUS_KIND_SPECIAL_HI, marth_specialhi_exec)
        .status(ExecStop, *FIGHTER_STATUS_KIND_SPECIAL_HI, marth_specialhi_exec_stop)
        .game_acmd("game_specialhi", marth_game_specialhi, Default)
        .game_acmd("game_specialairhi", marth_game_specialhi, Default)
        .effect_acmd("effect_specialhi", marth_effect_specialhi, Default)
        .effect_acmd("effect_specialairhi", marth_effect_specialairhi, Default)
        .sound_acmd("sound_specialhi", marth_sound_specialhi, Default)
        .sound_acmd("sound_specialairhi", marth_sound_specialairhi, Default)
        .expression_acmd("expression_specialhi", marth_expression_specialhi, Default)
        .expression_acmd("expression_specialairhi", marth_expression_specialhi, Default)
        .game_acmd("game_specialhiend", marth_specialhiend_stub, Default)
        .effect_acmd("effect_specialhiend", marth_specialhiend_stub, Default)
        .sound_acmd("sound_specialhiend", marth_specialhiend_stub, Default)
        .expression_acmd("expression_specialhiend", marth_specialhiend_stub, Default)
        .install();
}
