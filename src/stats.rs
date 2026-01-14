use std::collections::HashMap;

use crate::types::{Amt, Mult};


#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AttributeType {
    Strength,
    Dexterity,
    Perception,
    Constitution,
    Charisma,
    Intelligence,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SkillType {
    MeleeCombat,
    Markmanship,
    Dodge,
    Medicine,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CapabilityType {
    MoveSpeed,
    CarryWeight,
    SightRange,
    MeleeDamage,
    PainResistance,
}

#[derive(Debug, Clone, Copy)]
pub struct Attribute {
    pub base: Amt,
    pub modifier: Mult,
    pub bonus: Amt,
}

impl Attribute {
    pub fn new(val: f32) -> Self {
        Self{ base: Amt::new(val), modifier: Mult::ONE, bonus: Amt::ZERO }
    }

    pub fn total(&self) -> Amt {
        (self.base + self.bonus) * self.modifier
    }
}

pub struct Skill {
    pub level: u32,
    pub xp: Amt,
    pub parent_attr: AttributeType,
}

impl Skill {
    pub fn new(parent: AttributeType) -> Self {
        Self { level: 0, xp: Amt::ZERO, parent_attr: parent }
    }

    pub fn gain_xp(&mut self, amount: Amt, attr_val: Amt) {
        self.xp += amount;

        while self.xp >= 100.0 {
            self.xp = Amt::ZERO;
            self.level += 1;
        }
    }
}

pub struct CharacterStats {
    pub attributes: HashMap<AttributeType, Atrribute>,
    pub skills: HashMap<SkillType, Skill>,
}

impl CharacterStats {
    pub fn new() -> Self {
        let mut attributes = HashMap::new();
        let mut skills = HashMap::new();
    }
}
