use super::*;

unsafe extern "C" fn marth_frame(fighter: &mut L2CFighterCommon) {
    let boma = smash::app::sv_system::battle_object_module_accessor(fighter.lua_state_agent);

    if is_weiss(boma) {
        // Mode switching
        let kinetic_motion = std::mem::transmute::<u64, &mut smash::app::FighterKineticEnergyMotion>(KineticModule::get_energy(boma, *FIGHTER_KINETIC_ENERGY_ID_MOTION));
        let selected_dust = WorkModule::get_int(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_INT_SELECTED_DUST_TYPE);
        if selected_dust == DUST_TYPE_NORMAL {
            WorkModule::set_float(boma, DUST_NONE_COLOR_R, FIGHTER_MARTH_INSTANCE_WORK_ID_FLOAT_DUST_EFFECT_R);
            WorkModule::set_float(boma, DUST_NONE_COLOR_G, FIGHTER_MARTH_INSTANCE_WORK_ID_FLOAT_DUST_EFFECT_G);
            WorkModule::set_float(boma, DUST_NONE_COLOR_B, FIGHTER_MARTH_INSTANCE_WORK_ID_FLOAT_DUST_EFFECT_B);
            AttackModule::set_power_up(boma, 1.0);
            AttackModule::set_reaction_mul(boma, 1.0);
            DamageModule::set_damage_mul(boma, 1.0);
            DamageModule::set_reaction_mul(boma, 1.0);
        } else if selected_dust == DUST_TYPE_FIRE {
            WorkModule::set_float(boma, DUST_FIRE_COLOR_R, FIGHTER_MARTH_INSTANCE_WORK_ID_FLOAT_DUST_EFFECT_R);
            WorkModule::set_float(boma, DUST_FIRE_COLOR_G, FIGHTER_MARTH_INSTANCE_WORK_ID_FLOAT_DUST_EFFECT_G);
            WorkModule::set_float(boma, DUST_FIRE_COLOR_B, FIGHTER_MARTH_INSTANCE_WORK_ID_FLOAT_DUST_EFFECT_B);
            AttackModule::set_power_up(boma, DUST_FIRE_ATTACK_POWER_MUL);
            AttackModule::set_reaction_mul(boma, DUST_FIRE_ATTACK_REACTION_MUL);
            DamageModule::set_damage_mul(boma, DUST_FIRE_DAMAGE_TAKEN_MUL);
            DamageModule::set_reaction_mul(boma, DUST_FIRE_DAMAGE_REACTION_MUL);
        } else if selected_dust == DUST_TYPE_LIGHTNING {
            WorkModule::set_float(boma, DUST_LIGHTNING_COLOR_R, FIGHTER_MARTH_INSTANCE_WORK_ID_FLOAT_DUST_EFFECT_R);
            WorkModule::set_float(boma, DUST_LIGHTNING_COLOR_G, FIGHTER_MARTH_INSTANCE_WORK_ID_FLOAT_DUST_EFFECT_G);
            WorkModule::set_float(boma, DUST_LIGHTNING_COLOR_B, FIGHTER_MARTH_INSTANCE_WORK_ID_FLOAT_DUST_EFFECT_B);
            smash::app::lua_bind::FighterKineticEnergyMotion::set_speed_mul(kinetic_motion, DUST_LIGHTNING_MOTION_SPEED_MUL);
            fighter.clear_lua_stack();
            lua_args!(fighter, FIGHTER_KINETIC_ENERGY_ID_CONTROL, DUST_LIGHTNING_AIR_SPEED_LIMIT);
            sv_kinetic_energy::set_limit_speed(fighter.lua_state_agent);
            fighter.clear_lua_stack();
            lua_args!(fighter, FIGHTER_KINETIC_ENERGY_ID_CONTROL, DUST_LIGHTNING_AIR_SPEED_STABLE);
            sv_kinetic_energy::set_stable_speed(fighter.lua_state_agent);
            AttackModule::set_power_up(boma, DUST_LIGHTNING_ATTACK_POWER_MUL);
            AttackModule::set_reaction_mul(boma, DUST_LIGHTNING_ATTACK_REACTION_MUL);
            DamageModule::set_damage_mul(boma, DUST_LIGHTNING_DAMAGE_TAKEN_MUL);
            DamageModule::set_reaction_mul(boma, DUST_LIGHTNING_DAMAGE_REACTION_MUL);
        } else if selected_dust == DUST_TYPE_ICE {
            WorkModule::set_float(boma, DUST_ICE_COLOR_R, FIGHTER_MARTH_INSTANCE_WORK_ID_FLOAT_DUST_EFFECT_R);
            WorkModule::set_float(boma, DUST_ICE_COLOR_G, FIGHTER_MARTH_INSTANCE_WORK_ID_FLOAT_DUST_EFFECT_G);
            WorkModule::set_float(boma, DUST_ICE_COLOR_B, FIGHTER_MARTH_INSTANCE_WORK_ID_FLOAT_DUST_EFFECT_B);
            smash::app::lua_bind::FighterKineticEnergyMotion::set_speed_mul(kinetic_motion, DUST_ICE_MOTION_SPEED_MUL);
            fighter.clear_lua_stack();
            lua_args!(fighter, FIGHTER_KINETIC_ENERGY_ID_CONTROL, DUST_ICE_AIR_SPEED_STABLE);
            sv_kinetic_energy::set_stable_speed(fighter.lua_state_agent);
            AttackModule::set_power_up(boma, DUST_ICE_ATTACK_POWER_MUL);
            AttackModule::set_reaction_mul(boma, DUST_ICE_ATTACK_REACTION_MUL);
            DamageModule::set_damage_mul(boma, DUST_ICE_DAMAGE_TAKEN_MUL);
            DamageModule::set_reaction_mul(boma, DUST_ICE_DAMAGE_REACTION_MUL);
        }

        // Remove dust when enough damage has been taken
        let perc_select = WorkModule::get_float(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_FLOAT_PERCENTAGE_AT_SELECTION);
        if perc_select + DUST_REMOVE_DAMAGE_TAKEN <= DamageModule::damage(boma, 0) {
            WorkModule::set_int(boma, DUST_TYPE_NORMAL, FIGHTER_MARTH_INSTANCE_WORK_ID_INT_SELECTED_DUST_TYPE);
            WorkModule::set_float(boma, DUST_PERCENT_AT_SELECTION_NONE, FIGHTER_MARTH_INSTANCE_WORK_ID_FLOAT_PERCENTAGE_AT_SELECTION);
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
}

pub fn install() {
    Agent::new("marth")
        .on_line(Main, marth_frame)
        .install();
}
