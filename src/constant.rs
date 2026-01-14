use crate::types::{Mult, Rate};

pub struct WoundStats {
    pub pain_factor: Mult,
    pub bleed_factor: Mult,
    pub infection_chance: Rate, // 나중에 추가될 속성들 관리하기 편함
    pub organ_hit_chance: Rate,
    pub organ_hit_damage_mult: Mult,
}

pub const STATS_BURN: WoundStats =
    WoundStats {
        pain_factor: Mult(1.0),
        bleed_factor: Mult(0.0),
        infection_chance: Rate(0.5),
        organ_hit_chance: Rate(0.0),
        organ_hit_damage_mult: Mult(1.0),
    };

pub const STATS_BLUNT: WoundStats =
    WoundStats {
        pain_factor: Mult(0.6),
        bleed_factor: Mult(0.1),
        infection_chance: Rate(0.0),
        organ_hit_chance: Rate(0.4),
        organ_hit_damage_mult: Mult(1.5),
    };

pub const STATS_PENETRATING: WoundStats =
    WoundStats {
        pain_factor: Mult(0.2),
        bleed_factor: Mult(0.8),
        infection_chance: Rate(0.7),
        organ_hit_chance: Rate(0.9),
        organ_hit_damage_mult: Mult(1.0),
    };

pub const STATS_LACERATION: WoundStats =
    WoundStats {
        pain_factor: Mult::new(0.4),
        bleed_factor: Mult::new(1.0),
        infection_chance: Rate::new(1.0),
        organ_hit_chance: Rate::new(0.1),
        organ_hit_damage_mult: Mult::new(1.0),
    };

pub const STATS_AMPUTATION: WoundStats =
    WoundStats {
        pain_factor: Mult::new(1.0),
        bleed_factor: Mult::new(1.3),
        infection_chance: Rate::new(1.0),
        organ_hit_chance: Rate::new(0.0),
        organ_hit_damage_mult: Mult::new(1.0),        
    };

pub const NATURAL_HEAL_MULT: Mult = Mult::new(0.1);
pub const HEALING_MULT: Mult = Mult::new(0.1);
pub const SLEEP_HEAL_MULT: Mult = Mult::new(1.5);
pub const COMA_HEAL_MULT: Mult = Mult::new(1.2);
pub const SLEEP_HUNGER_MULT: Mult = Mult::new(0.66);
pub const COMA_HUNGER_MULT: Mult = Mult::new(0.83);
pub const ADRENALINE_MULT: Mult = Mult::new(0.9);
pub const ANDRENALINE_DECREASE_MULT: Mult = Mult::new(1.0);
pub const WOUND_HUNGER_MULT: Mult = Mult::new(0.05);
pub const BLOOD_REDUCTION_MULT: Mult = Mult::new(0.1);
pub const TREAT_REDUCTION_MULT: Mult = Mult::new(0.01);
pub const BODYPART_HUNGER_CONSUMPTION_MULT: Mult = Mult::new(0.1);
