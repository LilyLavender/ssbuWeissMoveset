use super::*;

unsafe extern "C" fn marth_frame(fighter: &mut L2CFighterCommon) {
    let boma = smash::app::sv_system::battle_object_module_accessor(fighter.lua_state_agent);

    // Mode switching
    let selected_dust = WorkModule::get_int(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_INT_SELECTED_DUST_TYPE);
    let applied_dust = WorkModule::get_int(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_INT_APPLIED_DUST_TYPE);
    if selected_dust != applied_dust {
        apply_dust(boma, selected_dust);
        if has_kinetics(applied_dust) && !has_kinetics(selected_dust) {
            reset_kinetics(fighter);
        }
        WorkModule::set_int(boma, selected_dust, FIGHTER_MARTH_INSTANCE_WORK_ID_INT_APPLIED_DUST_TYPE);
    }
    if has_kinetics(selected_dust) {
        apply_kinetics(fighter, selected_dust);
    }

    // Air dash momentum
    if WorkModule::is_flag(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_FLAG_AIR_DASH_CARRY) {
        if StatusModule::status_kind(boma) == *FIGHTER_STATUS_KIND_FALL {
            let speed_x = WorkModule::get_float(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_FLOAT_AIR_DASH_CARRY_X);
            let speed_y = WorkModule::get_float(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_FLOAT_AIR_DASH_CARRY_Y);
            sv_kinetic_energy!(set_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_CONTROL, speed_x, 0.0);
            sv_kinetic_energy!(set_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_GRAVITY, 0.0, speed_y);
        }
        WorkModule::off_flag(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_FLAG_AIR_DASH_CARRY);
    }

    // Tilt body during airdash and up b
    let status = StatusModule::status_kind(boma);
    if status == *FIGHTER_STATUS_KIND_ESCAPE_AIR
    || status == *FIGHTER_STATUS_KIND_ESCAPE_AIR_SLIDE {
        helper::apply_body_tilt(boma, WorkModule::get_float(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_FLOAT_AIR_DASH_ANGLE));
    } else if status == *FIGHTER_STATUS_KIND_SPECIAL_HI {
        helper::apply_body_tilt(boma, WorkModule::get_float(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_FLOAT_SPECIAL_HI_TILT));
    }

    // Handle entry glyph
    helper::entry_glyph_tick(boma);

    // Down b wheel follows
    specials::speciallw::wheel_follow_tick(boma);
    specials::speciallw::wheel_linger_tick(boma);

    // Reset lightning extra airdash when landing or on ledge
    if fighter.global_table[SITUATION_KIND] == *SITUATION_KIND_GROUND
    || StatusModule::status_kind(boma) == *FIGHTER_STATUS_KIND_CLIFF_CATCH {
        WorkModule::off_flag(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_FLAG_AIR_DASH_SECOND_USED);
        WorkModule::off_flag(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_FLAG_SPECIAL_AIR_LW_USED);
    } else if WorkModule::is_flag(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_FLAG_SPECIAL_AIR_LW_USED) {
        WorkModule::unable_transition_term(boma, *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_SPECIAL_LW);
    }

    // Remove dust when enough damage has been taken
    let perc_select = WorkModule::get_float(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_FLOAT_PERCENTAGE_AT_SELECTION);
    if perc_select + DUST_REMOVE_DAMAGE_TAKEN <= DamageModule::damage(boma, 0) {
        WorkModule::set_int(boma, DUST_TYPE_NORMAL, FIGHTER_MARTH_INSTANCE_WORK_ID_INT_SELECTED_DUST_TYPE);
        WorkModule::set_float(boma, DUST_PERCENT_AT_SELECTION_NONE, FIGHTER_MARTH_INSTANCE_WORK_ID_FLOAT_PERCENTAGE_AT_SELECTION);
        helper::entry_glyph_on(boma);
        macros::EFFECT(fighter, Hash40::new("marth_entry"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
    }

    // Remove dust (no effect) on death and training mode reset
    if StatusModule::status_kind(boma) == *FIGHTER_STATUS_KIND_DEAD || !sv_information::is_ready_go() {
        WorkModule::on_flag(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_FLAG_DUST_FIRE_USABLE);
        WorkModule::on_flag(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_FLAG_DUST_LIGHTNING_USABLE);
        WorkModule::on_flag(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_FLAG_DUST_ICE_USABLE);
        WorkModule::set_int(boma, DUST_TYPE_NORMAL, FIGHTER_MARTH_INSTANCE_WORK_ID_INT_SELECTED_DUST_TYPE);
        WorkModule::set_float(boma, DUST_PERCENT_AT_SELECTION_NONE, FIGHTER_MARTH_INSTANCE_WORK_ID_FLOAT_PERCENTAGE_AT_SELECTION);
    }

    // Summon glow effect
    WorkModule::inc_int(fighter.module_accessor, FIGHTER_MARTH_INSTANCE_WORK_ID_INT_EFFECT_COUNT);
    let effect_count = WorkModule::get_int(fighter.module_accessor, FIGHTER_MARTH_INSTANCE_WORK_ID_INT_EFFECT_COUNT);
    let r = WorkModule::get_float(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_FLOAT_DUST_EFFECT_R);
    let g = WorkModule::get_float(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_FLOAT_DUST_EFFECT_G);
    let b = WorkModule::get_float(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_FLOAT_DUST_EFFECT_B);
    if effect_count == FRAME_DUST_GLOW_REFRESH_COUNT_1 || effect_count == FRAME_DUST_GLOW_REFRESH_COUNT_2 {
        macros::EFFECT_FOLLOW_ALPHA(fighter, Hash40::new("sys_aura_light"), Hash40::new("haver"), 0, 0, 0, 0, 0, 0, 4.0, true, 1.0);
        macros::LAST_EFFECT_SET_COLOR(fighter, r, g, b);
    }
    if effect_count >= FRAME_DUST_GLOW_RESET_COUNT {
        macros::EFFECT_OFF_KIND(fighter, Hash40::new("sys_aura_light"), false, false);
        macros::EFFECT_FOLLOW_ALPHA(fighter, Hash40::new("sys_aura_light"), Hash40::new("haver"), 0, 0, 0, 0, 0, 0, 4.0, true, 1.0);
        macros::LAST_EFFECT_SET_COLOR(fighter, r, g, b);
        WorkModule::set_int(fighter.module_accessor, 0, FIGHTER_MARTH_INSTANCE_WORK_ID_INT_EFFECT_COUNT);
    }
}

// Set color & modifiers
unsafe fn apply_dust(boma: *mut BattleObjectModuleAccessor, dust: i32) {
    let (r, g, b, attack_power, attack_reaction, damage_taken, damage_reaction) = if dust == DUST_TYPE_FIRE {
        (DUST_FIRE_COLOR_R, DUST_FIRE_COLOR_G, DUST_FIRE_COLOR_B, DUST_FIRE_ATTACK_POWER_MUL, DUST_FIRE_ATTACK_REACTION_MUL, DUST_FIRE_DAMAGE_TAKEN_MUL, DUST_FIRE_DAMAGE_REACTION_MUL)
    } else if dust == DUST_TYPE_LIGHTNING {
        (DUST_LIGHTNING_COLOR_R, DUST_LIGHTNING_COLOR_G, DUST_LIGHTNING_COLOR_B, DUST_LIGHTNING_ATTACK_POWER_MUL, DUST_LIGHTNING_ATTACK_REACTION_MUL, DUST_LIGHTNING_DAMAGE_TAKEN_MUL, DUST_LIGHTNING_DAMAGE_REACTION_MUL)
    } else if dust == DUST_TYPE_ICE {
        (DUST_ICE_COLOR_R, DUST_ICE_COLOR_G, DUST_ICE_COLOR_B, DUST_ICE_ATTACK_POWER_MUL, DUST_ICE_ATTACK_REACTION_MUL, DUST_ICE_DAMAGE_TAKEN_MUL, DUST_ICE_DAMAGE_REACTION_MUL)
    } else {
        (DUST_NONE_COLOR_R, DUST_NONE_COLOR_G, DUST_NONE_COLOR_B, 1.0, 1.0, 1.0, 1.0)
    };
    WorkModule::set_float(boma, r, FIGHTER_MARTH_INSTANCE_WORK_ID_FLOAT_DUST_EFFECT_R);
    WorkModule::set_float(boma, g, FIGHTER_MARTH_INSTANCE_WORK_ID_FLOAT_DUST_EFFECT_G);
    WorkModule::set_float(boma, b, FIGHTER_MARTH_INSTANCE_WORK_ID_FLOAT_DUST_EFFECT_B);
    AttackModule::set_power_up(boma, attack_power);
    AttackModule::set_reaction_mul(boma, attack_reaction);
    DamageModule::set_damage_mul(boma, damage_taken);
    DamageModule::set_reaction_mul(boma, damage_reaction);
}

// If a dust changes kinetics, ie is lightning or ice
fn has_kinetics(dust: i32) -> bool {
    dust == DUST_TYPE_LIGHTNING || dust == DUST_TYPE_ICE
}

// Applies kinetics from dust modes
unsafe fn apply_kinetics(fighter: &mut L2CFighterCommon, dust: i32) {
    let boma = fighter.module_accessor;
    let kinetic_motion = std::mem::transmute::<u64, &mut smash::app::FighterKineticEnergyMotion>(KineticModule::get_energy(boma, *FIGHTER_KINETIC_ENERGY_ID_MOTION));
    if dust == DUST_TYPE_LIGHTNING {
        smash::app::lua_bind::FighterKineticEnergyMotion::set_speed_mul(kinetic_motion, DUST_LIGHTNING_MOTION_SPEED_MUL);
        sv_kinetic_energy!(set_limit_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_CONTROL, DUST_LIGHTNING_AIR_SPEED_LIMIT);
        sv_kinetic_energy!(set_stable_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_CONTROL, DUST_LIGHTNING_AIR_SPEED_STABLE);
    } else if dust == DUST_TYPE_ICE {
        smash::app::lua_bind::FighterKineticEnergyMotion::set_speed_mul(kinetic_motion, DUST_ICE_MOTION_SPEED_MUL);
        sv_kinetic_energy!(set_stable_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_CONTROL, DUST_ICE_AIR_SPEED_STABLE);
    }
}

// Resets all kinetics from dust modes
unsafe fn reset_kinetics(fighter: &mut L2CFighterCommon) {
    let boma = fighter.module_accessor;
    let kinetic_motion = std::mem::transmute::<u64, &mut smash::app::FighterKineticEnergyMotion>(KineticModule::get_energy(boma, *FIGHTER_KINETIC_ENERGY_ID_MOTION));
    let air_speed_x_stable = WorkModule::get_param_float(boma, hash40("air_speed_x_stable"), 0);
    smash::app::lua_bind::FighterKineticEnergyMotion::set_speed_mul(kinetic_motion, 1.0);
    sv_kinetic_energy!(set_limit_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_CONTROL, air_speed_x_stable);
    sv_kinetic_energy!(set_stable_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_CONTROL, air_speed_x_stable);
}

pub fn install() {
    Agent::new("marth")
        .set_costume(marked_costumes())
        .on_line(Main, marth_frame)
        .install();
}
