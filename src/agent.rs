use crate::{health::{Body, BodyState}, types::Amt};

#[derive (Debug, Clone, PartialEq, Eq)]
pub enum AgentState {
    Idle,
    Working,
    Moving,
    Sleeping,
    Combat,
    Dead,
}

pub struct Agent {
    pub id: u32,
    pub name: String,
    pub faction_id: u32,
    pub current_sector_id: u32,
    pub state: AgentState,
    pub body: Body,
}

impl Agent {
    pub fn tick(&mut self, delta_time: Amt) {
        if self.body.body_state == BodyState::Dead { self.state = AgentState::Dead; }
        if self.state == AgentState::Dead { return; }
        self.body.tick(delta_time);
    }

    pub fn update_needs(&mut self, dt: f32) {
        match self.kind {
            AgentType::Human | AgentType::Animal => {
                self.body.hunger += 0.5 * dt;
                if self.state != AgentState::Sleeping {
                    self.needs.energy -= 0.3 * dt;
                }
            }
            AgentType::Machine => {
                if self.state != AgentState::Sleeping {
                    self.needs.energy -= 0.1 * dt;
                }
            }
        }
    }

    fn decide_behavior(&mut self) {
        if self.state == AgentState::Dead { return; }

        if self.needs.energy <= 0.0 {
            self.state = AgentState::Sleeping;
        }
    }
}
