use super::*;

pub mod gigas;

// HELPER
// Handle hitboxes & sfx for each hit of the final smash
unsafe fn marth_final_gigas_attack(fighter: &mut L2CFighterCommon, hit: i32) {
    let boma = fighter.module_accessor;
    let y = WorkModule::get_float(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_FLOAT_FINAL_GIGAS_Y) - PostureModule::pos_y(boma);
    AttackModule::clear_all(boma);
    
    // Startup
    if hit != FINAL_HIT_TYPE_STARTUP {
        SoundModule::play_se(boma, Hash40::new("se_marth_final04"), true, false, false, false, smash::app::enSEType(0));
    }
    
    // Paralyzer
    if hit == FINAL_HIT_TYPE_PARALYZER {
        macros::ATTACK(fighter, 0, 0, Hash40::new("top"), 10.0, 361, 100, 50, 0, 9.0, 0.0, y + 18.0, -6.0, Some(0.0), Some(y + 4.0), Some(58.0), 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, f32::NAN, 0.0, 0, false, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_paralyze"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_CUTUP, *ATTACK_REGION_SWORD);
    }

    // Launcher
    if hit == FINAL_HIT_TYPE_LAUNCHER {
        macros::ATTACK(fighter, 0, 0, Hash40::new("top"), 35.0, 45, 60, 0, 90, 15.0, 0.0, y + 18.0, -6.0, Some(0.0), Some(y + 4.0), Some(58.0), 1.5, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, f32::NAN, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_CUTUP, *ATTACK_REGION_SWORD);
        macros::ATTACK(fighter, 1, 0, Hash40::new("top"), 35.0, 45, 60, 0, 90, 15.0, 0.0, y + 40.0, 0.0, Some(0.0), Some(y + 90.0), Some(40.0), 1.5, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, f32::NAN, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_CUTUP, *ATTACK_REGION_SWORD);
        AttackModule::set_force_reaction(boma, 0, true, false);
        AttackModule::set_force_reaction(boma, 1, true, false);
        AttackModule::set_final_finish_cut_in(boma, 0, true, false, -1.0, false);
        AttackModule::set_final_finish_cut_in(boma, 1, true, false, -1.0, false);
    }
}

// STATUS
unsafe extern "C" fn marth_final_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    WorkModule::off_flag(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_FLAG_FINAL_GIGAS_ACTIVE);
    WorkModule::off_flag(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_FLAG_FINAL_GIGAS_DONE);
    WorkModule::set_int(boma, 0, FIGHTER_MARTH_INSTANCE_WORK_ID_INT_FINAL_FRAME);
    WorkModule::set_int(boma, FINAL_HIT_TYPE_STARTUP, FIGHTER_MARTH_INSTANCE_WORK_ID_INT_FINAL_GIGAS_HIT);
    WorkModule::set_int(boma, FINAL_HIT_TYPE_STARTUP, FIGHTER_MARTH_INSTANCE_WORK_ID_INT_FINAL_GIGAS_HIT_ON);
    smashline::original_status(Main, fighter, *FIGHTER_STATUS_KIND_FINAL)(fighter);
    fighter.sub_shift_status_main(L2CValue::Ptr(marth_final_main_loop as *const () as _))
}

unsafe extern "C" fn marth_final_main_loop(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    WorkModule::inc_int(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_INT_FINAL_FRAME);
    let frame = WorkModule::get_int(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_INT_FINAL_FRAME);

    // Summon, set camera
    if frame == FINAL_GIGAS_SUMMON_FRAME {
        if let Some(gigas) = gigas_article_id() {
            ArticleModule::generate_article(boma, gigas, false, -1);
        }
        SoundModule::play_se(boma, Hash40::new("se_marth_appear01"), true, false, false, false, smash::app::enSEType(0));
        if PostureModule::lr(boma) > 0.0 {
            camera!(fighter, *MA_MSC_CMD_CAMERA_CAM_RECT, 55, -50, 45, 0);
        } else {
            camera!(fighter, *MA_MSC_CMD_CAMERA_CAM_RECT, 50, -55, 45, 0);
        }
    }

    // Motion
    if frame == FINAL_GIGAS_SUMMON_FRAME + FINAL_GIGAS_STARTUP_FRAMES {
        let motion = if fighter.global_table[SITUATION_KIND].get_i32() == *SITUATION_KIND_GROUND {
            "final_point"
        } else {
            "final_air_point"
        };
        MotionModule::change_motion(boma, Hash40::new(motion), 0.0, 1.0, false, 0.0, false, false);
    }

    // Background
    if frame == 2 {
        EffectModule::remove_screen(boma, Hash40::new("bg_marth_final"), -1);
        macros::EFFECT(fighter, Hash40::new("marth_final_line_bg"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
    }

    // Spawn hitboxes
    let hit = WorkModule::get_int(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_INT_FINAL_GIGAS_HIT);
    if hit != WorkModule::get_int(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_INT_FINAL_GIGAS_HIT_ON) {
        WorkModule::set_int(boma, hit, FIGHTER_MARTH_INSTANCE_WORK_ID_INT_FINAL_GIGAS_HIT_ON);
        marth_final_gigas_attack(fighter, hit);
    }

    // Trans on end
    if (WorkModule::is_flag(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_FLAG_FINAL_GIGAS_DONE) && MotionModule::is_end(boma))
    || frame >= FINAL_FRAME_LIMIT {
        let status = if fighter.global_table[SITUATION_KIND].get_i32() == *SITUATION_KIND_GROUND {
            FIGHTER_STATUS_KIND_WAIT
        } else {
            FIGHTER_STATUS_KIND_FALL
        };
        fighter.change_status(status.into(), false.into());
    }
    0.into()
}

unsafe extern "C" fn marth_final_end(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    EffectModule::kill_kind(boma, Hash40::new("sys_final_aura"), true, true);
    AttackModule::clear_all(boma);
    camera!(fighter, *MA_MSC_CMD_CAMERA_CAM_RESET);

    EffectModule::remove_screen(boma, Hash40::new("bg_marth_final"), -1);
    EffectModule::kill_kind(boma, Hash40::new("marth_final_line_bg"), false, true);

    if !WorkModule::is_flag(boma, FIGHTER_MARTH_INSTANCE_WORK_ID_FLAG_FINAL_GIGAS_DONE) {
        if let Some(gigas) = gigas_article_id() {
            ArticleModule::remove_exist(boma, gigas, smash::app::ArticleOperationTarget(*ARTICLE_OPE_TARGET_ALL));
        }
        gigas::remove_gigas_glyph(boma);
    }
    notify_event_msc_cmd!(fighter, Hash40::new("fighter_msc_cmd_self_end_final"));
    0.into()
}

pub fn install() {
    Agent::new("weiss")
        .status(Main, *FIGHTER_STATUS_KIND_FINAL, marth_final_main)
        .status(End, *FIGHTER_STATUS_KIND_FINAL, marth_final_end)
        .install();

    gigas::install();
}
