use crate::types::Clmp;

pub enum SoulIntegrity {
    Stable,
    Compromised,
    Corrupted,
    Critical,
    Lost,
}

pub struct Soul {
    humanity: Clmp,
    sanity: Clmp,
}

impl Soul {
    pub fn new() -> Self {
        Self {
            humanity: Clmp::new(100.0, 0.0, 100.0),
            sanity: Clmp::new(100.0 ,0.0, 100.0),
        }
    }

    pub fn get_humanity(&self) -> SoulIntegrity {
        let val = self.humanity.get();
        if val >= 80.0 { return SoulIntegrity::Stable; }
        if val >= 50.0 { return SoulIntegrity::Compromised; }
        if val >= 20.0 { return SoulIntegrity::Corrupted; }
        if val >= 0.0 { return SoulIntegrity::Critical; }
        SoulIntegrity::Lost
    }

    pub fn get_sanity(&self) -> SoulIntegrity {
        let val = self.sanity.get();
        if val >= 80.0 { return SoulIntegrity::Stable; }
        if val >= 50.0 { return SoulIntegrity::Compromised; }
        if val >= 20.0 { return SoulIntegrity::Corrupted; }
        if val >= 0.0 { return SoulIntegrity::Critical; }
        SoulIntegrity::Lost
    }
}
