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
    for (t_boma, aim_y) in shard_candidates(owner_id) {
        // Get distance
        let dx = PostureModule::pos_x(t_boma) - x;
        let dy = PostureModule::pos_y(t_boma) + aim_y - y;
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

// Rets everything iceshard can target & their aim_ys
unsafe fn shard_candidates(owner_id: u32) -> Vec<(*mut BattleObjectModuleAccessor, f32)> {
    let mut out = Vec::new();
    for i in 0..lua_bind::FighterManager::entry_count(singletons::FighterManager()) {
        // Ignore owner and inactive
        let id = Fighter::get_id_from_entry_id(i);
        if id == owner_id || !sv_battle_object::is_active(id) {
            continue;
        }

        // Ignore KO'd fighters
        let f_boma = sv_battle_object::module_accessor(id);
        if StatusModule::status_kind(f_boma) != *FIGHTER_STATUS_KIND_DEAD {
            out.push((f_boma, WorkModule::get_param_float(f_boma, hash40("height"), 0) / 2.0));
        }

        // Handle popo/nana
        if smash::app::utility::get_kind(&mut *f_boma) == *FIGHTER_KIND_POPO {
            let partner = WorkModule::get_int(f_boma, *FIGHTER_POPO_INSTANCE_WORK_ID_INT_PARTNER_OBJECT_ID) as u32;
            if partner != 0 && sv_battle_object::is_active(partner) {
                let p_boma = sv_battle_object::module_accessor(partner);
                if StatusModule::status_kind(p_boma) != *FIGHTER_STATUS_KIND_DEAD {
                    out.push((p_boma, WorkModule::get_param_float(p_boma, hash40("height"), 0) / 2.0));
                }
            }
        }
    }

    // Get all items
    let items = singletons::ItemManager();
    for i in 0..lua_bind::ItemManager::get_num_of_active_item_all(items) {
        let item = lua_bind::ItemManager::get_active_item(items, i) as *mut smash::app::Item;
        if item.is_null() {
            continue;
        }
        let i_boma = lua_bind::Item::item_module_accessor(item) as *mut BattleObjectModuleAccessor;

        // Only if item has hurtboxes & not invincible
        let damageable = HitModule::get_part_size(i_boma, 0) > 0 && HitModule::get_total_status(i_boma, 0) as i32 == *HIT_STATUS_NORMAL;
        if !damageable {
            continue;
        }
        
        // Add aim_y, only ret if exists
        // Also works as a filter
        if let Some(aim_y) = item_aim_y(smash::app::utility::get_kind(&mut *i_boma)) {
            out.push((i_boma, aim_y));
        }
    }
    out
}

// Rets aim_y for agent if exists
fn item_aim_y(kind: i32) -> Option<f32> {
    let assists_pokemon: [i32; 114] = [
        *ITEM_KIND_ANDROSS,
        *ITEM_KIND_GOROH,
        *ITEM_KIND_WALUIGI,
        *ITEM_KIND_STAFY,
        *ITEM_KIND_DEVIL,
        *ITEM_KIND_METROID,
        *ITEM_KIND_HAMMERBROS,
        *ITEM_KIND_JOE,
        *ITEM_KIND_JEFF,
        *ITEM_KIND_SHADOW,
        *ITEM_KIND_WRIGHT,
        *ITEM_KIND_LIN,
        *ITEM_KIND_NINTENDOGS,
        *ITEM_KIND_MIDNA,
        *ITEM_KIND_MOTHERBRAIN,
        *ITEM_KIND_ELEKA,
        *ITEM_KIND_GHIRAHIM,
        *ITEM_KIND_STARMAN,
        *ITEM_KIND_SHERIFF,
        *ITEM_KIND_SKULLKID,
        *ITEM_KIND_ASHLEY,
        *ITEM_KIND_WANWAN,
        *ITEM_KIND_MONSTERS,
        *ITEM_KIND_KAWASHIMA,
        *ITEM_KIND_RIKI,
        *ITEM_KIND_TVGAME,
        *ITEM_KIND_SABLE,
        *ITEM_KIND_TAKAMARU,
        *ITEM_KIND_NIGHTMARE,
        *ITEM_KIND_JIRO,
        *ITEM_KIND_ROBIN,
        *ITEM_KIND_CYBORG,
        *ITEM_KIND_GUILE,
        *ITEM_KIND_SHIOKARAZU,
        *ITEM_KIND_KRYSTAL,
        *ITEM_KIND_MOON,
        *ITEM_KIND_ZERO,
        *ITEM_KIND_ALUCARD,
        *ITEM_KIND_AKIRA,
        *ITEM_KIND_BOMBERMAN,
        *ITEM_KIND_DARKKNIGHT,
        *ITEM_KIND_HEBIGARASU,
        *ITEM_KIND_KAWASAKI,
        *ITEM_KIND_LIOLEUS,
        *ITEM_KIND_SHOVELKNIGHT,
        *ITEM_KIND_RODIN,
        *ITEM_KIND_KNUCKLES,
        *ITEM_KIND_KOZUKATA,
        *ITEM_KIND_SUKAPON,
        *ITEM_KIND_BAITO,
        *ITEM_KIND_CLAPTRAP,
        *ITEM_KIND_DRIVER,
        *ITEM_KIND_DOSSUN,
        *ITEM_KIND_SPRINGMAN,
        *ITEM_KIND_WILYCAPSULE,
        *ITEM_KIND_FLYANDHAND,
        *ITEM_KIND_VINCE,
        *ITEM_KIND_TIKI,
        *ITEM_KIND_NIKKI,

        *ITEM_KIND_NYARTH,
        *ITEM_KIND_MARUMINE,
        *ITEM_KIND_TOSAKINTO,
        *ITEM_KIND_HITODEMAN,
        *ITEM_KIND_KABIGON,
        *ITEM_KIND_TOGEPY,
        *ITEM_KIND_KIREIHANA,
        *ITEM_KIND_SIRNIGHT,
        *ITEM_KIND_METAGROSS,
        *ITEM_KIND_FIRE,
        *ITEM_KIND_MEW,
        *ITEM_KIND_ENTEI,
        *ITEM_KIND_SUICUNE,
        *ITEM_KIND_LUGIA,
        *ITEM_KIND_LATIASLATIOS,
        *ITEM_KIND_KYOGRE,
        *ITEM_KIND_DEOXYS,
        *ITEM_KIND_EIEVUI,
        *ITEM_KIND_YUKINOOH,
        *ITEM_KIND_YAYAKOMA,
        *ITEM_KIND_KOFUURAI,
        *ITEM_KIND_MAAIIKA,
        *ITEM_KIND_GIRATINA,
        *ITEM_KIND_DARKRAI,
        *ITEM_KIND_ZOROARK,
        *ITEM_KIND_MELOETTA,
        *ITEM_KIND_GENESECT,
        *ITEM_KIND_TSUTARJA,
        *ITEM_KIND_MIJUMARU,
        *ITEM_KIND_HARIMARON,
        *ITEM_KIND_FOKKO,
        *ITEM_KIND_GOGOAT,
        *ITEM_KIND_PEROPPAFU,
        *ITEM_KIND_DEDENNE,
        *ITEM_KIND_PALKIA,
        *ITEM_KIND_ARCEUS,
        *ITEM_KIND_VICTINI,
        *ITEM_KIND_KYUREM,
        *ITEM_KIND_KELDEO,
        *ITEM_KIND_XERNEAS,
        *ITEM_KIND_METAMON,
        *ITEM_KIND_ROKONA,
        *ITEM_KIND_NASSYA,
        *ITEM_KIND_KITERUGUMA,
        *ITEM_KIND_MIMIKKYU,
        *ITEM_KIND_SOLGALEO,
        *ITEM_KIND_LUNALA,
        *ITEM_KIND_ROKON,
        *ITEM_KIND_RAICHUA,
        *ITEM_KIND_NAMAKOBUSHI,
        *ITEM_KIND_TOGEDEMARU,
        *ITEM_KIND_KASEY,
        *ITEM_KIND_KAPUKOKEKO,
        *ITEM_KIND_MARSHADOW,
        *ITEM_KIND_HASSAM,
    ];
    let bosses: [i32; 12] = [
        *ITEM_KIND_MASTERHAND,
        *ITEM_KIND_CRAZYHAND,
        *ITEM_KIND_GALLEOM,
        *ITEM_KIND_GANONBOSS,
        *ITEM_KIND_DRACULA,
        *ITEM_KIND_DRACULA2,
        *ITEM_KIND_MARX,
        *ITEM_KIND_LIOLEUSBOSS,
        *ITEM_KIND_KOOPAG,
        *ITEM_KIND_KIILA,
        *ITEM_KIND_DARZ,
        *ITEM_KIND_PLAYABLE_MASTERHAND,
    ];

    if assists_pokemon.contains(&kind) {
        Some(ICESHARD_ASSIST_AIM_Y)
    } else if bosses.contains(&kind) {
        Some(ICESHARD_BOSS_AIM_Y)
    } else {
        None
    }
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
