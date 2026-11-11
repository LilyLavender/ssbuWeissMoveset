use super::*;

pub mod statusglyph;
pub mod statusmove;
pub mod statuspillar;
pub mod statusburst;

// Shared Pre for all statuses
pub unsafe fn iceshard_init_settings(boma: *mut BattleObjectModuleAccessor) {
    StatusModule::init_settings(
        boma,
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
}

pub fn install() {
    statusglyph::install();
    statusmove::install();
    statuspillar::install();
    statusburst::install();
}