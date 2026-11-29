use super::*;

// Global
pub const STICK_THRESHOLD: f32 = 0.707;     // sin & cos component of 45°

// Dust consts
pub const DUST_TYPE_NORMAL: i32 = 0;
pub const DUST_TYPE_FIRE: i32 = 1;
pub const DUST_TYPE_LIGHTNING: i32 = 2;
pub const DUST_TYPE_ICE: i32 = 3;
pub const DUST_REMOVE_DAMAGE_TAKEN: f32 = 30.0;
pub const DUST_PERCENT_AT_SELECTION_NONE: f32 = 999.0;

// Dust glow colors
pub const DUST_NONE_COLOR_R: f32 = 0.0;
pub const DUST_NONE_COLOR_G: f32 = 0.0;
pub const DUST_NONE_COLOR_B: f32 = 0.0;
pub const DUST_FIRE_COLOR_R: f32 = 4.0;
pub const DUST_FIRE_COLOR_G: f32 = 0.0;
pub const DUST_FIRE_COLOR_B: f32 = 0.0;
pub const DUST_LIGHTNING_COLOR_R: f32 = 4.0;
pub const DUST_LIGHTNING_COLOR_G: f32 = 4.0;
pub const DUST_LIGHTNING_COLOR_B: f32 = 0.0;
pub const DUST_ICE_COLOR_R: f32 = 0.0;
pub const DUST_ICE_COLOR_G: f32 = 4.0;
pub const DUST_ICE_COLOR_B: f32 = 4.0;

// Dust mode modifiers
pub const DUST_FIRE_ATTACK_POWER_MUL: f32 = 1.4;            // Fire: Damage dealt mul
pub const DUST_FIRE_ATTACK_REACTION_MUL: f32 = 1.25;        // Fire: Knockback dealt mul
pub const DUST_FIRE_DAMAGE_TAKEN_MUL: f32 = 1.3;            // Fire: Damage taken mul
pub const DUST_FIRE_DAMAGE_REACTION_MUL: f32 = 1.2;         // Fire: Knockback taken mul
pub const DUST_ICE_MOTION_SPEED_MUL: f32 = 0.8;             // Ice: Speed mul
pub const DUST_ICE_AIR_SPEED_STABLE: f32 = 0.8;             // Ice: Air speed
pub const DUST_ICE_ATTACK_POWER_MUL: f32 = 0.8;             // Ice: Damage dealt mul
pub const DUST_ICE_ATTACK_REACTION_MUL: f32 = 0.8;          // Ice: Knockback dealt mul
pub const DUST_ICE_DAMAGE_TAKEN_MUL: f32 = 0.6;             // Ice: Damage taken mul
pub const DUST_ICE_DAMAGE_REACTION_MUL: f32 = 0.75;         // Ice: Knockback taken mul
pub const DUST_LIGHTNING_MOTION_SPEED_MUL: f32 = 1.4;       // Lightning: Speed mul
pub const DUST_LIGHTNING_AIR_SPEED_STABLE: f32 = 1.35;      // Lightning: Air speed
pub const DUST_LIGHTNING_AIR_SPEED_LIMIT: f32 = 3.4;        // Lightning: Max air speed
pub const DUST_LIGHTNING_ATTACK_POWER_MUL: f32 = 0.8;       // Lightning: Damage dealt mul
pub const DUST_LIGHTNING_ATTACK_REACTION_MUL: f32 = 0.8;    // Lightning: Knockback dealt mul
pub const DUST_LIGHTNING_DAMAGE_TAKEN_MUL: f32 = 1.1;       // Lightning: Damage taken mul
pub const DUST_LIGHTNING_DAMAGE_REACTION_MUL: f32 = 1.1;    // Lightning: Knockback taken mul

// Weiss
pub const FRAME_DUST_GLOW_REFRESH_COUNT_1: i32 = 5;     // 
pub const FRAME_DUST_GLOW_REFRESH_COUNT_2: i32 = 10;    // 
pub const FRAME_DUST_GLOW_RESET_COUNT: i32 = 20;        // 
// Smash attacks
pub const ATTACK_S4_LIGHTNING_HIT_COUNT: i32 = 8;                   // Number of lightning hitboxes
pub const ATTACK_S4_LIGHTNING_START_Z: f32 = 10.0;                  // Offset lightning starts from
pub const ATTACK_S4_LIGHTNING_STEP_Z: f32 = 8.0;                    // Lightning count
pub const ATTACK_S4_LIGHTNING_STEP_Y_PER_STICK: f32 = 6.0;          // Mul for stick y for new lightnings
pub const ATTACK_HI4_ICE_POS_Z_START: f32 = 16.0;                   // Uncharged distance of pillars
pub const ATTACK_HI4_ICE_SIZE_START: f32 = 0.7;                     // Uncharged pillar effect scale
pub const ATTACK_HI4_ICE_POS_Y_MULT: f32 = 0.75;                    // Multiplier for how far the hitboxes rise each frame
pub const ATTACK_HI4_ICE_HITBOX_SIZE_MULT_START: f32 = 0.8;         // Uncharged multiplier for the hitbox size
pub const ATTACK_HI4_CHARGE_FRAMES: i32 = 59;                       // Number of frames up smash can be charged for
pub const ATTACK_HI4_CHARGE_POS_Z_STEP: f32 = 4.0 / 59.0;           // Distance the pillars move outward per charge frame
pub const ATTACK_HI4_CHARGE_SIZE_STEP: f32 = 0.4 / 59.0;            // Effect scale gained per charge frame
pub const ATTACK_HI4_CHARGE_HITBOX_SIZE_MULT_STEP: f32 = 0.02;      // Hitbox size multiplier gained per frame
// Neutral Special
pub const SPECIAL_N_NORMAL_HIT_COUNT: i32 = 7;      // Number of rapid hits with no dust
pub const SPECIAL_N_FIRE_SELF_DAMAGE: f32 = 12.0;   // Self-damage from explosion
// Side special
pub const SPECIAL_S_CHARGE_FRAME: f32 = 6.0;    // Frames of charging for a floor glyph
// Up special
pub const SPECIAL_HI_STARTUP_FRAMES: f32 = 8.0;     // Frames before speed kicks in
pub const SPECIAL_HI_TRAVEL_FRAMES: f32 = 14.0;     // Frames of travel
pub const SPECIAL_HI_SPEED_START: f32 = 5.4;        // Initial speed
pub const SPECIAL_HI_SPEED_END: f32 = 1.4;          // End speed
pub const SPECIAL_HI_END_FRAMES: f32 = 16.0;        // Frames after speed is cut and before transing into special fall
pub const SPECIAL_HI_END_ANIM_FRAMES: f32 = 20.0;   // Frames of the end animation to play
pub const SPECIAL_HI_ANGLE: f32 = 70.0;             // Travel angle by default
pub const SPECIAL_HI_STICK_ANGLE: f32 = 20.0;       // Max degrees the stick can affect the angle
pub const SPECIAL_HI_STICK_DEADZONE: f32 = 0.3;     // Stick x requirement for angling
pub const SPECIAL_HI_HIT_STAGE_FRAMES: f32 = 5.0;   // Frames between each lunge weakening step
pub const SPECIAL_HI_HIT_DECAY: f32 = 0.5;          // Pct of lunge's damage lost by the end
// Down special
pub const SPECIAL_LW_WHEEL_FRAME: f32 = 10.0;           // Frame motion freezes on while selecting
pub const SPECIAL_LW_WHEEL_RADIUS: f32 = 13.0;          // Distance of icons from the center
pub const SPECIAL_LW_ICON_SIZE: f32 = 1.0;              // Size multiplier of icons
pub const SPECIAL_LW_ICON_HIGHLIGHT_SCALE: f32 = 1.3;   // Size multiplier of the highlighted icon
pub const SPECIAL_LW_CHOSEN_LINGER_FRAMES: i32 = 35;    // Frames the chosen icon stays after choosing
pub const SPECIAL_LW_AIR_FALL_MIN_FRAME: f32 = 2.0;     // Leaving the ground after this status frame drops into FALL
pub const SPECIAL_LW_GLYPH_TELEPORT_DROP: f32 = 10.0;   // Units below the glyph to teleport to
// Air dash
pub const AIR_DASH_SPEED: f32 = 2.6;                // Airdash speed
pub const AIR_DASH_FRAMES: f32 = 10.0;              // Frame count
pub const AIR_DASH_INTANGIBLE_FRAMES: f32 = 4.0;    // Intangible frames (starting at first)
pub const AIR_DASH_CANCEL_FRAME: f32 = 6.0;         // Cancel into aerials, specials, double jump starting at this frame
pub const AIR_DASH_END_SPEED_MUL: f32 = 0.35;       // Momentum kept transitioning into fall

// Glyph
pub const GLYPH_TYPE_AIR: i32 = 0;                      // Aerial glyph (tap)
pub const GLYPH_TYPE_FLOOR: i32 = 1;                    // Floor glyph (hold)
pub const GLYPH_OFFSET_X: f32 = 24.0;                   // Glyph spawn distance offset x
pub const GLYPH_OFFSET_Y: f32 = 26.0;                   // Glyph spawn distance offset y
pub const GLYPH_FLOOR_RAY_LENGTH: f32 = 60.0;           // Length of raycheck to place floor glyph
pub const GLYPH_FLOOR_Y_OFFSET: f32 = 0.3;              // Floor glyph height above floor
pub const GLYPH_SLOPE_SAMPLE_X: f32 = 5.0;              // Distance on either side of the slope to sample
pub const GLYPH_SLOPE_MAX_DEG: f32 = 40.0;              // Steepest slope a floor glyph can place on
pub const GLYPH_SLOPE_LEDGE_DROP: f32 = 10.0;           // How far off the floor to ignore
pub const GLYPH_SLOPE_FLAT_DEG: f32 = 5.0;              // Floor glyph slope this far off of flat count as flat for burst
pub const GLYPH_AIR_YAW: f32 = 65.0;                    // Degrees from camera to fighter glyph's effect faces (0 = camera, 90 = fighter)
pub const GLYPH_AIR_SIZE: f32 = 0.6;                    // Size of aerial glyph's effect
pub const GLYPH_FLOOR_SIZE: f32 = 0.7;                  // Size of floor glyph's effect
pub const ENTRY_GLYPH_SIZE: f32 = 0.5;                  // Entry glyph size
pub const ENTRY_GLYPH_Y: f32 = 1.0;                     // Entry glyph height
pub const ENTRY_GLYPH_FRAMES: i32 = 30;                 // Entry glyph frames before fading
pub const PILLAR_LIFE_FRAMES: i32 = 24;                 // Life (pillar)
pub const BURST_LIFE_FRAMES: i32 = 20;                  // Life (burst)
pub const ICESHARD_HOMING_SPEED: f32 = 4.0;             // Iceshard movement speed
pub const ICESHARD_LIFE_FRAMES: i32 = 60;               // Life (iceshard)
pub const ICESHARD_TARGET_SEARCH_RANGE: f32 = 120.0;    // Max distance for targetting
pub const ICESHARD_SURFACE_LOOKAHEAD: f32 = 1.5;        // Frames of travel the iceshard checks ahead for shattering
pub const ICESHARD_ASSIST_AIM_Y: f32 = 6.0;             // Height above an assist or pokemon to aim at
pub const ICESHARD_BOSS_AIM_Y: f32 = 15.0;              // Height above a boss to aim at

// Final Smash
pub const FINAL_GIGAS_SUMMON_FRAME: i32 = 30;           // Frame of start anim Gigas is summoned on
pub const FINAL_FRAME_LIMIT: i32 = 360;                 // Frames before Weiss leaves start pose (failsafe)
pub const FINAL_GIGAS_OFFSET_X: f32 = -31.0;            // Gigas offset x relative to Weiss
pub const FINAL_GIGAS_FLOOR_RAY_UP: f32 = 5.0;          // Height raycheck starts at
pub const FINAL_GIGAS_FLOOR_RAY_LENGTH: f32 = 60.0;     // Length of raycheck
pub const FINAL_GIGAS_SCALE: f32 = 2.6;                 // Gigas size mul
pub const FINAL_GIGAS_FLASH_FRAMES: i32 = 14;           // Frames Gigas flashes for
pub const FINAL_GIGAS_STARTUP_FRAMES: i32 = 12;         // Frames of startup before swing
pub const FINAL_GIGAS_FADE_FRAMES: i32 = 20;            // Frames fadeout takes
pub const FINAL_GIGAS_GLYPH_SIZE: f32 = 2.0;            // Summoning glyph size mul
// Final smash consts
pub const FINAL_HIT_TYPE_STARTUP: i32 = 0;      // Final startup "hit"
pub const FINAL_HIT_TYPE_PARALYZER: i32 = 1;    // Final paralyzing hit
pub const FINAL_HIT_TYPE_LAUNCHER: i32 = 2;     // Final launching hit

// Params
pub const PARAM_ATTACK_COMBO_MAX: i32 = 3;
pub const PARAM_COMBO_ATTACK_12_END: f32 = 36.0;
pub const PARAM_COMBO_ATTACK_13_END: f32 = 36.0;
pub const PARAM_WALK_ACCEL_MUL: f32 = 0.11;
pub const PARAM_WALK_SPEED_MAX: f32 = 1.12;
pub const PARAM_GROUND_BRAKE: f32 = 0.13;
pub const PARAM_RUN_ACCEL_MUL: f32 = 0.11;
pub const PARAM_RUN_ACCEL_ADD: f32 = 0.04;
pub const PARAM_RUN_SPEED_MAX: f32 = 2.06;
pub const PARAM_DASH_SPEED: f32 = 2.48;
pub const PARAM_AIR_ACCEL_X_MUL: f32 = 0.04;
pub const PARAM_AIR_SPEED_X_STABLE: f32 = 1.134;
pub const PARAM_AIR_BRAKE_X: f32 = 0.009;
pub const PARAM_AIR_ACCEL_Y: f32 = 0.092;
pub const PARAM_AIR_SPEED_Y_STABLE: f32 = 1.65;
pub const PARAM_AIR_BRAKE_Y: f32 = 0.009;
pub const PARAM_DIVE_SPEED_Y: f32 = 2.64;
pub const PARAM_JUMP_INITIAL_Y: f32 = 19.58;
pub const PARAM_JUMP_Y: f32 = 35.6;
pub const PARAM_MINI_JUMP_Y: f32 = 17.18;
pub const PARAM_LANDING_ATTACK_AIR_FRAME_LW: f32 = 9.0;
pub const PARAM_JUMP_AERIAL_Y: f32 = 35.6;
pub const PARAM_JUMP_SPEED_X_MAX: f32 = 1.3;
pub const PARAM_JUMP_AERIAL_SPEED_X_MUL: f32 = 0.9;
pub const PARAM_WEIGHT: f32 = 89.0;
