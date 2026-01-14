
use std::{f32, ops::{Add, AddAssign, Mul, Sub, SubAssign}};

use crate::error::SimError;



#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Rate(f32);

impl Rate {
    pub const ZERO: Self = Self(0.0);
    pub const ONE: Self = Self(1.0);

    pub const fn new(value: f32) -> Self {
        if value < 0.0 { Self(0.0) }
        else if value > 1.0 { Self(1.0) }
        else { Self(value) }
    }
    pub fn new_result(value: f32) -> Result<Self, SimError> {
        if value > 1.0 || value < 0.0 {
            return Err(SimError::InvalidRate(value));
        }
        Ok(Self(value))
    }
   
    pub fn get(&self) -> f32 { self.0 }
    pub fn assing(&mut self, val: f32) { self.0 = val.clamp(0.0, 1.0)}
    pub fn check(&self, rng_val: f32) -> bool { rng_val < self.0 }
    pub fn invert(&self) -> Self { Self::new(1.0 - self.get()) }
    pub fn add_point_result(&self, point: f32) -> Result<Self, SimError> { Self::new_result(self.0 + point) }
    pub fn add_point(&self, point:f32) -> Self { Self::new(self.0 + point) }
}

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Mult(f32);

impl Mult {    
    pub const ZERO: Self = Self(0.0);
    pub const ONE: Self = Self(1.0);

    pub const fn new(value: f32) -> Self {
        if value < 0.0 { Self(0.0) }
        else { Self(value) }
    }
    pub fn new_result(value: f32) -> Result<Self, SimError> {
        if value < 0.0 {
            return Err(SimError::InvalidMult(value));
        }
        Ok(Self(value))
    }
    
    pub fn get(&self) -> f32 { self.0 }
    pub fn apply(&self, app_val: f32) -> f32 { app_val * self.0 }
    pub fn assign(&mut self, val: f32) { self.0 = val.max(0.0) }
    pub fn add_point(&self, point: f32) -> Self { Self::new(self.0 + point) }
    pub fn add_point_result(&self, point: f32) -> Result<Self, SimError> { Self::new_result(self.0 + point) }
    pub fn rev(&self) -> Self {
        if self.0 <= f32::EPSILON {
            return Self::ZERO;
        }
        Self::new(1.0 / self.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Amt(pub f32);

impl Amt {    
    pub const ZERO: Self = Self(0.0);
    pub const fn new(value: f32) -> Self { Self(value.max(0.0)) }
    pub fn new_result(value: f32) -> Result<Self, SimError> {
        if value < 0.0 {
            return Err(SimError::InvalidAmt(value));
        }
        Ok(Self(value))
    }
    pub fn get(&self) -> f32 { self.0 }
    pub fn apply(&self, app_val: f32) -> f32 { app_val * self.0 }
    pub fn assign(&mut self, val: f32) { self.0 = val.max(0.0); }
    pub fn add_val(&self, point:f32) -> Self { Self::new(self.0 + point) }
    pub fn add_val_result(&self, point: f32) -> Result<Self, SimError> { Self::new_result(self.0 + point) }
    pub fn rev(&self) -> Self { Self::new(1.0 / self.0) }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Clmp {
    val: f32,
    min: f32,
    max: f32,
}

impl Clmp {
    pub fn new(val: f32, min: f32, max: f32) -> Self {
        Self {
            val: val.clamp(min, max),
            min,
            max,
        }
    }
     pub fn new_result(val: f32, min:f32, max:f32) -> Result<Self, SimError> {
        if val < min || val > max {
            return Err(SimError::InvalidClmp(val, min, max));
        }
         Ok(Self{
             val,
             min,
             max,
         })
    }
    
    pub fn get(&self) -> f32 { self.val }
    pub fn assign(&mut self, val: f32) { self.val = val; val.clamp(self.min, self.max); }
    pub fn add_point(&self, point:f32) -> Self { Self::new(self.val + point, self.min, self.max) }
    pub fn add_point_result(&self, point: f32) -> Result<Self, SimError> { Self::new_result(self.val + point, self.min, self.max) }
    
    pub fn ratio(&self) -> Rate {
        if self.max == self.min { return Rate::ZERO; }
        Rate::new((self.val - self.min) / (self.max - self.min))
    }

    pub fn expand(&mut self, new_min: f32, new_max: f32) {
        self.min = new_min;
        self.max = new_max;
        self.val = self.val.clamp(self.min, self.max);
    }
}

impl Add<Amt> for Clmp {
    type Output = Clmp;

    fn add(self, rhs: Amt) -> Self::Output {
        Clmp {
            val: (self.val + rhs.get()).clamp(self.min, self.max),
            min: self.min,
            max: self.max,
        }
    }
}

impl Sub<Amt> for Clmp {
    type Output = Clmp;

    fn sub(self, rhs: Amt) -> Self::Output {
        Clmp {
            val: (self.val - rhs.get()).clamp(self.min, self.max),
            min: self.min,
            max: self.max,
        }
    }
}

impl AddAssign<Amt> for Clmp {
    fn add_assign(&mut self, rhs: Amt) {
        self.val = (self.val + rhs.get()).clamp(self.min, self.max);
    }
}

impl SubAssign<Amt> for Clmp {
    fn sub_assign(&mut self, rhs: Amt) {
        self.val = (self.val - rhs.get()).clamp(self.min, self.max);
    }
}

macro_rules! impl_ops {
    (mul $LHS:ty, $RHS:ty => $Output:ty) => {
        impl std::ops::Mul<$RHS> for $LHS {
            type Output = $Output;
            fn mul(self, rhs: $RHS) -> Self::Output {
                <$Output>::new(self.get() * rhs.get())
            }
        }
    };

    (add $LHS:ty, $RHS:ty => $Output:ty) => {
        impl std::ops::Add<$RHS> for $LHS {
            type Output = $Output;
            fn add(self, rhs: $RHS) -> Self::Output {
                <$Output>::new(self.get() + rhs.get())
            }
        }
    };

    (sub $LHS:ty, $RHS:ty => $Output:ty) => {
        impl std::ops::Sub<$RHS> for $LHS {
            type Output = $Output;
            fn sub(self, rhs: $RHS) -> Self::Output {
                <$Output>::new(self.get() - rhs.get())
            }
        }
    };

    (add_assign $LHS:ty, $RHS:ty ) => {
        impl std::ops::AddAssign<$RHS> for $LHS {
            fn add_assign(&mut self, rhs: $RHS) {
                self.assign(self.get() + rhs.get())
            }
        }
    };

    (sub_assign $LHS:ty, $RHS:ty ) => {
        impl std::ops::SubAssign<$RHS> for $LHS {
            fn sub_assign(&mut self, rhs: $RHS) {
                self.assign(self.get() - rhs.get())
            }
        }
    };
}

impl_ops!(mul Rate, Rate => Rate);
impl_ops!(add Rate, Rate => Rate);
impl_ops!(mul Rate, Amt => Amt);
impl_ops!(mul Rate, Mult => Mult);

impl_ops!(mul Mult, Mult => Mult);
impl_ops!(add Mult, Mult => Mult);
impl_ops!(sub Mult, Mult => Mult);
impl_ops!(mul Mult, Amt => Amt);
impl_ops!(mul Mult, Rate => Mult);

impl_ops!(mul Amt, Amt => Amt);
impl_ops!(add Amt, Amt => Amt);
impl_ops!(sub Amt, Amt => Amt);
impl_ops!(mul Amt, Mult => Amt);
impl_ops!(mul Amt, Rate => Amt);
impl_ops!(add_assign Amt, Amt);
impl_ops!(sub_assign Amt, Amt);

macro_rules! impl_cmp {
    ($Type:ty) => {
        impl PartialEq<f32> for $Type {
            fn eq(&self, other: &f32) -> bool { self.get() == *other}
        }
        
        impl PartialOrd<f32> for $Type {
            fn partial_cmp(&self, other: &f32) -> Option<std::cmp::Ordering> {
                self.get().partial_cmp(other)
            }
        }
        
        impl PartialEq<$Type> for f32 {
            fn eq(&self, other: &$Type) -> bool { *self == other.get() }
        }
        
        impl PartialOrd<$Type> for f32 {
            fn partial_cmp(&self, other: &$Type) -> Option<std::cmp::Ordering> {
                self.partial_cmp(&other.get())
            }
        }
    };
}

impl_cmp!(Amt);
impl_cmp!(Rate);
impl_cmp!(Mult);
impl_cmp!(Clmp);
