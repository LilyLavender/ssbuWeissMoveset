use super::*;
use the_csk_collection_api::{Hash40Type, TipsDatabaseEntry, UnsignedIntType};

const TIPS: &[(u32, &str, &str, &str)] = &[
    (2969, "level_beginner", "topic_story", ""),
    (2970, "level_beginner", "topic_story", ""),
    (2971, "level_beginner", "topic_story", ""),
    (2972, "level_beginner", "topic_story", ""),
    (2973, "level_beginner", "", "down_1"),
    (2974, "level_middle", "", "down_1"),
    (2975, "level_beginner", "topic_technic", ""),
    (2976, "level_beginner", "topic_technic", ""),
    (2977, "level_beginner", "topic_technic", ""),
    (2978, "level_beginner", "", "neutral_1"),
    (2979, "level_middle", "", "neutral_1"),
    (2980, "level_beginner", "", "side_1"),
    (2981, "level_beginner", "", "side_1"),
    (2982, "level_middle", "", "side_1"),
    (2983, "level_beginner", "", "up_1"),
    (2984, "level_middle", "", "up_1"),
    (2985, "level_beginner", "", "down_1"),
    (2986, "level_beginner", "", "final_1"),
    (2987, "level_beginner", "topic_technic", ""),
];

fn hash_or_none(name: &str) -> Hash40Type {
    Hash40Type::Overwrite(if name.is_empty() { 0 } else { hash40(name) })
}

pub fn add_tips() {
    for (index, &(number, level, topic, skill_kind)) in TIPS.iter().enumerate() {
        let (series_type, series_key) = if index == 0 { ("relation_series", "ui_series_rwby") } else { ("", "") };
        the_csk_collection_api::add_tips_db_entry_info(&TipsDatabaseEntry {
            ui_tips_id: hash40(&format!("ui_tips_{:04}", number)),
            clone_from_ui_tips_id: None,
            save_no: UnsignedIntType::Overwrite(number),
            level: hash_or_none(level),
            topic: hash_or_none(topic),
            skill_kind: hash_or_none(skill_kind),
            ui_tips_unlock_id: hash_or_none(""),
            disp_order: UnsignedIntType::Overwrite(9969 + index as u32),
            type_0: hash_or_none("relation_chara"),
            key_0: hash_or_none("ui_chara_weiss"),
            type_1: hash_or_none(series_type),
            key_1: hash_or_none(series_key),
            type_2: hash_or_none(""),
            key_2: hash_or_none(""),
            type_3: hash_or_none(""),
            key_3: hash_or_none(""),
            type_4: hash_or_none(""),
            key_4: hash_or_none(""),
            type_5: hash_or_none(""),
            key_5: hash_or_none(""),
            type_6: hash_or_none(""),
            key_6: hash_or_none(""),
            type_7: hash_or_none(""),
            key_7: hash_or_none(""),
            type_8: hash_or_none(""),
            key_8: hash_or_none(""),
        });
    }
}
