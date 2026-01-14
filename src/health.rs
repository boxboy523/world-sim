use std::collections::HashMap;

use crate::constant::*;
use crate::error::SimError;
use crate::types::{Amt, Clmp, Mult, Rate};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WoundId(pub u32);
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BodyPartId(pub u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrganType {
    Protection, // 장기 보호
    Brain,      // 파괴 시 즉사
    Heart,      // 파괴 시 급속 출혈
    Lungs,      // 파괴 시 스태미나 페널티
    Stomach,    // 파괴 시 섭취 불가
    Liver,      // 파괴 시 해독 불가
    None,       // 장기 없음
}

#[derive(Debug, Clone)]
pub struct VitalOrgan {
    pub o_type: OrganType,
    pub health: Clmp,
    pub size: Rate,
    pub function: Mult, 
}

impl VitalOrgan {
    pub fn new(o_type: OrganType, max_hp: f32, size: Rate) -> Self {
        Self { o_type, health: Clmp::new(max_hp, 0.0, max_hp), size, function: Mult::ONE }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BodyPartType {
    Core,
    Sensor,
    Manipulator,
    Locomotor,
    Tail,
    Storage,
}

#[derive(Debug, Clone)]
pub struct BodyPart {
    pub id: BodyPartId,
    pub part_type: BodyPartType,
    pub label: String,
    pub parent_id: Option<BodyPartId>,
    
    pub max_health: Amt,
    pub size: Mult,
    pub muscle_development: Amt,
    pub training_xp: Rate,
    
    pub wounds: Vec<Wound>,
    pub organs: Vec<VitalOrgan>,
    
    pub is_broken: bool,
    pub is_severed: bool,
}

impl BodyPart {    
    pub fn get_health(&self) -> Clmp {
        let mut health =
            Clmp::new(
                self.max_health.get(),
                (-1.0) * self.max_health.get(),
                self.max_health.get());
        for w in self.wounds.iter() {
            health -= w.damage;
        }
        return health;
    }

    fn get_organ_hit_chance(&self, w_type: &WoundType, damage: Amt, organ: &VitalOrgan) -> Rate {
        let severity_factor = (damage.get() / self.max_health.get()).min(1.0);
        let type_mod = w_type.get_wound_stats().organ_hit_chance.get();
        Rate::new((severity_factor * type_mod * organ.size.get() * 2.0).min(0.9))
    }
    
    pub fn train(&mut self, effort: f32) {
        // 이미 유전적 한계(2.0)라면 더 안 오름 (스테로이드 필요)
        if self.muscle_development >= Amt::new(2.0) { return; }

        self.training_xp = match self.training_xp.add_point_result(0.01) {
            Ok(rate) => rate,
            Err(_) => Rate::ZERO
        };
    }

    pub fn take_damage(&mut self, id: WoundId, w_type: WoundType, damage: Amt, rng_val: f32) {
        let wound = Wound::new(id, self.part_type, w_type, damage);
        self.wounds.push(wound);

        let current_hp = self.get_health();

        if current_hp <= 0.0 {
            self.is_broken = true;
        }
        
        if current_hp <= self.max_health.get() * (-1.0) {
            self.is_severed = true;
        }

        if !self.organs.is_empty() {
            let hit_chance = match self.organs.first() {
                Some(organ) => self.get_organ_hit_chance(&w_type, damage, organ),
                None => Rate::ZERO,
            };
            if hit_chance.check(rng_val) {
                if let Some(organ) = self.organs.first_mut() {
                    let organ_dmg = w_type.get_wound_stats().organ_hit_damage_mult * damage;
                    organ.health -= organ_dmg;
                    println!("⚠️ 내부 장기 피격! {:?} (HP: {:.1})", organ.o_type, organ.health.get());
                }
            }
        }
    }

    pub fn tick(&mut self, dt: Amt, metabolism: Mult, heal_mult: Mult) -> (Amt, Amt) {
        let base_cost = if self.part_type == BodyPartType::Sensor { Amt::new(3.0) } else { Amt::new(1.0)};
        let mut consumed_hunger = self.size * metabolism * BODYPART_HUNGER_CONSUMPTION_MULT * base_cost * dt;
        
        let mut bleeding = Amt::new(0.0);
        for w in self.wounds.iter_mut() {
            consumed_hunger += w.tick(dt, metabolism, heal_mult);
            bleeding += w.bleeding * dt;
        }
        self.wounds.retain(|w| w.damage > 0.0);
        return (consumed_hunger, bleeding);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WoundType {
    Laceration,
    Blunt,
    Burn,
    Penetrating,
    Amputation,
}

impl WoundType {
    pub fn get_wound_stats(&self) -> &'static WoundStats {
        match self {
            WoundType::Burn => &STATS_BURN,
            WoundType::Blunt => &STATS_BLUNT,
            WoundType::Laceration => &STATS_LACERATION,
            WoundType::Penetrating => &STATS_PENETRATING,
            WoundType::Amputation => &STATS_AMPUTATION,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Wound {
    pub id: WoundId,
    pub part: BodyPartType,
    pub severity: Amt,
    pub damage: Amt,
    pub bleeding: Amt,
    pub pain: Amt,
    pub wound_type: WoundType,

    pub treat: Option<Rate>,
}

impl Wound {
    pub fn new(id: WoundId, part: BodyPartType, wound_type: WoundType, severity: Amt) -> Self {
        let stats = wound_type.get_wound_stats();
        let pain = severity * stats.pain_factor;
        let bleeding = severity * stats.bleed_factor;
        Wound {
            id,
            part,
            severity,
            damage: severity,
            bleeding,
            pain,
            wound_type,
            treat: None
        }
    }

    pub fn tick(&mut self, dt: Amt, metabolism: Mult, heal_mult: Mult) -> Amt {
        let mut consumed_hunger =  dt * metabolism * WOUND_HUNGER_MULT * self.severity;

        if let Some(quality) = self.treat {
            let bleed_reduction = Rate::new(1.0 - (quality * BLOOD_REDUCTION_MULT * dt).get()); 
            self.bleeding = self.bleeding * bleed_reduction;
            self.treat = Some(quality.add_point((TREAT_REDUCTION_MULT * dt).get()));

            if quality < NATURAL_HEAL_MULT.get() {
                self.treat = None
            }
        }

        let cured = if let Some(quality) = self.treat {
            quality * metabolism * heal_mult
        } else {
            NATURAL_HEAL_MULT * metabolism
        } * dt * self.severity * HEALING_MULT;
        self.damage -= cured;
        self.pain -= cured * self.pain;
        consumed_hunger += cured;
        
        return consumed_hunger;
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BodyState {
    Normal,
    Sleep,
    Coma,
    Dead
}

#[derive(Debug, Clone)]
pub struct Body {
    blood: Clmp,
    max_pain: Amt,
    metabolism: Mult,
    pub hunger: Clmp,
    pub sleep: Clmp,
    
    bodyparts: HashMap<BodyPartId, BodyPart>,
    center_bodypart: BodyPartId,
    pub body_state: BodyState,

    adrenaline: Amt,

    wound_id_counter: u32,
    bodypart_id_counter: u32,
}

impl Body {    
    pub fn get_pain(&self) -> Amt {
        let mut pain = Amt::ZERO;
        for (_,b) in self.bodyparts.iter() {
            for w in b.wounds.iter() {
                pain += w.pain;
            }
        }
        pain -= self.adrenaline;
        pain
    }
    
    fn gen_wound_id(&mut self) -> WoundId {
        let wound_id = WoundId(self.wound_id_counter);
        self.wound_id_counter += 1;
        wound_id
    }

    fn gen_bodypart_id(&mut self) -> BodyPartId {
        let bodypart_id = BodyPartId(self.bodypart_id_counter);
        self.bodypart_id_counter += 1;
        bodypart_id
    }
    
    pub fn take_damage(&mut self, part_id: BodyPartId, w_type: WoundType, damage: Amt, rng_val: f32) -> Result<(), SimError> {
        if self.body_state == BodyState::Sleep {
            self.body_state = BodyState::Normal;
        }

        self.adrenaline += damage * ADRENALINE_MULT;

        let mut part_served: Option<BodyPart> = None;
        let mut organ_broken: Option<OrganType> = None;
        
        let id = self.gen_wound_id();
        
        if let Some(part) = self.bodyparts.get_mut(&part_id) {
            part.take_damage(id, w_type, damage, rng_val);

            for organ in &part.organs {
                if organ.health.get() <= 0.0 {
                   organ_broken = Some(organ.o_type);
                }
            }

            if part.is_severed {
                part_served = Some(self.bodyparts.remove(&part_id).ok_or(SimError::BodyPartNotFound)?);
            }
        }  else {
            return Err(SimError::BodyPartNotFound);
        }

        if let Some(o_type) = organ_broken {
            self.organ_broken(o_type);
        }

        if let Some(part) = part_served {
            if part_id == self.center_bodypart {
                println!("저런! 몸통이 바스라져 죽었습니다!");
                self.body_state = BodyState::Dead;
                return Ok(())
            } else {
                for organ in part.organs {
                    self.organ_broken(organ.o_type);
                }
            }
        }
        
        Ok(())
    }

    fn organ_broken(&mut self, o_type: OrganType) {
        match o_type {
            OrganType::Brain => {
                println!("저런! 뇌가 터져 죽었습니다!");
                self.body_state = BodyState::Dead;
            }
            _ => () // 나중에 다른 부위 파괴도 구현해야됨!
        };
    }

    pub fn treat_wound(&mut self, wound_id: WoundId, quality: Rate) -> Result<(), SimError> {
        let w = self.bodyparts.values_mut()
            .flat_map(|b| b.wounds.iter_mut())
            .find(|w| w.id == wound_id)
            .ok_or(SimError::WoundNotFound(wound_id))?;
        if let Some(_) = w.treat { return Err(SimError::WoundAlReadyHealed(wound_id)); }
        w.bleeding = w.bleeding * quality.invert();
        w.treat = Some(quality);
        Ok(())
    }

    pub fn tick(&mut self, dt: Amt) {
        if self.body_state == BodyState::Dead { return; }
        
        let hunger_rate = Rate::new(self.hunger.ratio().get() * 2.0);
        let sleep_rate = Rate::new(self.sleep.ratio().get() * 2.0);
        let blood_rate = Rate::new(self.sleep.ratio().get() * 2.0);

        self.metabolism = Mult::new((hunger_rate * sleep_rate * blood_rate).get());
        self.adrenaline = self.adrenaline - ANDRENALINE_DECREASE_MULT * dt;
        
        if self.body_state == BodyState::Normal && (self.metabolism < 0.1 || self.get_pain() > self.max_pain) {
            self.body_state = BodyState::Coma;
        } else {
            self.body_state = BodyState::Normal;
        }

        match self.body_state {
            BodyState::Normal => {
                if self.metabolism < 0.1 || self.get_pain() > self.max_pain {self.body_state = BodyState::Coma}
            },
            BodyState::Coma => {
                if self.metabolism >= 0.1 && self.get_pain() <= self.max_pain {self.body_state = BodyState::Normal}
            },
            BodyState::Sleep => (),
            BodyState::Dead => { unreachable!("unreachable body tick case!"); }
        }

        let heal_mult = match self.body_state {
            BodyState::Sleep => SLEEP_HEAL_MULT,
            BodyState::Coma => COMA_HEAL_MULT,
            _ => Mult::ONE,
        };

        let hunger_mult = match self.body_state {
            BodyState::Sleep => SLEEP_HUNGER_MULT,
            BodyState::Coma => COMA_HUNGER_MULT,
            _ => Mult::ONE,
        };
        
        for (_, b) in self.bodyparts.iter_mut() {
            let (h_loss, b_loss) = b.tick(dt, self.metabolism, heal_mult);
            self.hunger -= hunger_mult * h_loss;
            self.blood -= b_loss;
        }

        if self.hunger.ratio() <= 0.0 || self.blood.ratio() <= 0.0 {
            self.body_state = BodyState::Dead;
        }
    }
}
