use crate::data::Prob;

pub mod stats;
pub mod weapon;

#[derive(Debug, Clone, Copy)]
pub struct ItemTypeId(pub u32);
#[derive(Debug, Clone, Copy)]
pub struct ItemInstanceId(pub u32);

#[derive(Debug, Clone)]
pub struct FoodData {
    pub calories: f32,
    pub freshness: Prob,
    pub quality: Prob,
}

#[derive(Debug, Clone)]
pub enum ItemComponent {
    MeleeWeapon(weapon::MeleeWeaponData),
    HitscanWeapon(weapon::HitscanWeaponData),
    ProjectileWeapon(weapon::ProjectileWeaponData),
    ThrowWeapon(weapon::ThrowWeaponData),
    Food(FoodData)
}

#[derive(Debug, Clone)]
pub struct Item{
    pub components: Vec<ItemComponent>,
    pub uid: ItemInstanceId,
    pub type_id: ItemTypeId,
}

