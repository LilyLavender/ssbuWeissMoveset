use super::*;

unsafe extern "C" fn marth_escape_air_pre(fighter: &mut L2CFighterCommon) -> L2CValue {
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
        (*FIGHTER_LOG_MASK_FLAG_ACTION_TRIGGER_ON) as u64,
        0,
        0,
        0
    );
    0.into()
}

unsafe extern "C" fn marth_escape_air_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    WorkModule::on_flag(boma, *FIGHTER_INSTANCE_WORK_ID_FLAG_DISABLE_ESCAPE_AIR);

    // Set direction
    let lr = PostureModule::lr(boma);
    let mut dir_x = ControlModule::get_stick_x(boma);
    let mut dir_y = ControlModule::get_stick_y(boma);
    let len = (dir_x * dir_x + dir_y * dir_y).sqrt();
    if len < STICK_THRESHOLD {
        dir_x = lr;
        dir_y = 0.0;
    } else {
        dir_x /= len;
        dir_y /= len;
    }
    // Set aerial
    KineticModule::change_kinetic(boma, *FIGHTER_KINETIC_TYPE_MOTION_AIR);
    KineticModule::unable_energy(boma, *FIGHTER_KINETIC_ENERGY_ID_GRAVITY);
    sv_kinetic_energy!(set_speed, fighter, *FIGHTER_KINETIC_ENERGY_ID_MOTION, dir_x * AIR_DASH_SPEED, dir_y * AIR_DASH_SPEED);
    // Flip lr if applicable
    if dir_x * lr < 0.0 {
        PostureModule::reverse_lr(boma);
        PostureModule::update_rot_y_lr(boma);
    }
    let lr = PostureModule::lr(boma);
    // Set dash angle
    let dash_angle = dir_y.atan2(dir_x * lr).to_degrees();
    WorkModule::set_float(boma, dash_angle, FIGHTER_MARTH_INSTANCE_WORK_ID_FLOAT_AIR_DASH_ANGLE);

    // Bullshit that should be in ACMD lol
    HitModule::set_whole(boma, smash::app::HitStatus(*HIT_STATUS_XLU), 0);
    MotionModule::change_motion(boma, Hash40::new("escape_air"), 0.0, 1.0, false, 0.0, false, false);
    MotionModule::set_rate(boma, MotionModule::end_frame(boma) / AIR_DASH_FRAMES);
    macros::EFFECT(fighter, Hash40::new("sys_dash_smoke"), Hash40::new("top"), 0, 2, 0, 0, 0, 0, 1.0, 0, 0, 0, 0, 0, 0, true);
    ColorBlendModule::set_main_color(boma, &Vector4f { x: 0.55, y: 0.85, z: 1.0, w: 1.0 }, &Vector4f { x: 0.0, y: 0.0, z: 0.0, w: 1.0 }, 0.5, 0.5, 1, true);
    SoundModule::play_se(boma, Hash40::new("se_common_swing_03"), true, false, false, false, smash::app::enSEType(0));

    // Enable trans terms
    WorkModule::enable_transition_term_group(boma, *FIGHTER_STATUS_TRANSITION_GROUP_CHK_AIR_CLIFF);
    WorkModule::enable_transition_term_group(boma, *FIGHTER_STATUS_TRANSITION_GROUP_CHK_AIR_LANDING);
    WorkModule::enable_transition_term_group(boma, *FIGHTER_STATUS_TRANSITION_GROUP_CHK_AIR_ATTACK);
    WorkModule::enable_transition_term_group(boma, *FIGHTER_STATUS_TRANSITION_GROUP_CHK_AIR_SPECIAL);
    WorkModule::enable_transition_term_group(boma, *FIGHTER_STATUS_TRANSITION_GROUP_CHK_AIR_JUMP_AERIAL);

    // Fire attack
    if WorkModule::get_int(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_INT_SELECTED_DUST_TYPE) == DUST_TYPE_FIRE {
        macros::ATTACK(fighter, 0, 0, Hash40::new("top"), 5.0, 361, 50, 0, 40, 5.5, 0.0, 6.0, -2.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_NONE);
        let pos = Vector3f { x: 0.0, y: 0.0, z: 5.0 };
        let rot = Vector3f { x: 0.0, y: 0.0, z: 0.0 };
        EffectModule::req_follow(boma, Hash40::new("weiss_dash_fire"), Hash40::new("sword1"), &pos, &rot, 1.3, true, 0, 0, 0, 0, 0, false, false);
    }

    fighter.sub_shift_status_main(L2CValue::Ptr(marth_escape_air_main_loop as *const () as _))
}

unsafe extern "C" fn marth_escape_air_main_loop(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    let status_frame = fighter.global_table[STATUS_FRAME].get_f32();

    // Stop intangibility
    if status_frame >= AIR_DASH_INTANGIBLE_FRAMES {
        HitModule::set_whole(boma, smash::app::HitStatus(*HIT_STATUS_NORMAL), 0);
        ColorBlendModule::cancel_main_color(boma, 0);
    }

    // Apply speed and rotate at rot
    let dash_angle = WorkModule::get_float(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_FLOAT_AIR_DASH_ANGLE);
    helper::apply_body_tilt(boma, dash_angle);
    let rad = dash_angle.to_radians();
    sv_kinetic_energy!(set_speed, fighter, *FIGHTER_KINETIC_ENERGY_ID_MOTION, rad.cos() * AIR_DASH_SPEED * PostureModule::lr(boma), rad.sin() * AIR_DASH_SPEED);

    // Spawn speedlines
    if status_frame == 1.0 && !StopModule::is_stop(boma) {
        let pos = Vector3f { x: 0.0, y: 8.0 - 4.0 * rad.sin(), z: -4.0 * rad.cos() };
        let rot = Vector3f { x: -dash_angle, y: 0.0, z: 0.0 };
        EffectModule::req_follow(boma, Hash40::new("sys_attack_speedline"), Hash40::new("top"), &pos, &rot, 1.2, true, 0, 0, 0, 0, 0, false, false);
    }

    // sub trans
    if fighter.sub_transition_group_check_air_cliff().get_bool()
    || fighter.sub_transition_group_check_air_landing().get_bool() {
        return 1.into();
    }
    if status_frame >= AIR_DASH_CANCEL_FRAME {
        if fighter.sub_transition_group_check_air_attack().get_bool()
        || fighter.sub_transition_group_check_air_special().get_bool()
        || fighter.sub_transition_group_check_air_jump_aerial().get_bool() {
            return 1.into();
        }
    }

    // Carry speed into normal fall at end
    if status_frame >= AIR_DASH_FRAMES {
        let speed_x = KineticModule::get_sum_speed_x(boma, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN) * AIR_DASH_END_SPEED_MUL;
        let speed_y = KineticModule::get_sum_speed_y(boma, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN) * AIR_DASH_END_SPEED_MUL;
        WorkModule::set_float(boma, speed_x, FIGHTER_MARTH_INSTANCE_WORK_ID_FLOAT_AIR_DASH_CARRY_X);
        WorkModule::set_float(boma, speed_y, FIGHTER_MARTH_INSTANCE_WORK_ID_FLOAT_AIR_DASH_CARRY_Y);
        WorkModule::on_flag(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_FLAG_AIR_DASH_CARRY);
        fighter.change_status(FIGHTER_STATUS_KIND_FALL.into(), false.into());
        return 1.into();
    }
    0.into()
}

unsafe extern "C" fn marth_escape_air_exec(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    helper::apply_body_tilt(boma, WorkModule::get_float(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_FLOAT_AIR_DASH_ANGLE));
    0.into()
}

unsafe extern "C" fn marth_escape_air_end(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    
    // Clear hitboxes, energy, motion, tilt, effects
    HitModule::set_whole(boma, smash::app::HitStatus(*HIT_STATUS_NORMAL), 0);
    AttackModule::clear_all(boma);
    KineticModule::enable_energy(boma, *FIGHTER_KINETIC_ENERGY_ID_GRAVITY);
    MotionModule::set_rate(boma, 1.0);
    helper::apply_body_tilt(boma, 0.0);
    EffectModule::kill_kind(boma, Hash40::new("sys_attack_speedline"), false, true);
    EffectModule::kill_kind(boma, Hash40::new("weiss_dash_fire"), false, true);
    ColorBlendModule::cancel_main_color(boma, 0);
    
    // Allow second dash in lightning mode
    if WorkModule::get_int(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_INT_SELECTED_DUST_TYPE) == DUST_TYPE_LIGHTNING
    && !WorkModule::is_flag(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_FLAG_AIR_DASH_SECOND_USED) {
        WorkModule::on_flag(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_FLAG_AIR_DASH_SECOND_USED);
        WorkModule::off_flag(boma, *FIGHTER_INSTANCE_WORK_ID_FLAG_DISABLE_ESCAPE_AIR);
    }
    0.into()
}

// fuck acmd, me and the homies hate acmd
unsafe extern "C" fn marth_game_escapeair(_agent: &mut L2CAgentBase) {}
unsafe extern "C" fn marth_sound_escapeair(_agent: &mut L2CAgentBase) {}

pub fn install() {
    Agent::new("marth")
        .set_costume(marked_costumes())
        .status(Pre, *FIGHTER_STATUS_KIND_ESCAPE_AIR, marth_escape_air_pre)
        .status(Main, *FIGHTER_STATUS_KIND_ESCAPE_AIR, marth_escape_air_main)
        .status(End, *FIGHTER_STATUS_KIND_ESCAPE_AIR, marth_escape_air_end)
        .status(Exec, *FIGHTER_STATUS_KIND_ESCAPE_AIR, marth_escape_air_exec)
        .status(ExecStop, *FIGHTER_STATUS_KIND_ESCAPE_AIR, marth_escape_air_exec)
        .status(Pre, *FIGHTER_STATUS_KIND_ESCAPE_AIR_SLIDE, marth_escape_air_pre)
        .status(Main, *FIGHTER_STATUS_KIND_ESCAPE_AIR_SLIDE, marth_escape_air_main)
        .status(End, *FIGHTER_STATUS_KIND_ESCAPE_AIR_SLIDE, marth_escape_air_end)
        .status(Exec, *FIGHTER_STATUS_KIND_ESCAPE_AIR_SLIDE, marth_escape_air_exec)
        .status(ExecStop, *FIGHTER_STATUS_KIND_ESCAPE_AIR_SLIDE, marth_escape_air_exec)
        .game_acmd("game_escapeair", marth_game_escapeair, Default)
        .game_acmd("game_escapeairslide", marth_game_escapeair, Default)
        .sound_acmd("sound_escapeair", marth_sound_escapeair, Default)
        .sound_acmd("sound_escapeairslide", marth_sound_escapeair, Default)
        .install();
}
