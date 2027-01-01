use std::collections::VecDeque;

use crate::{model::transient::world::World, phases::{Payload, Phase, Transition, ability_actions::AbilityActions::*}};

pub mod blink;

pub enum AbilityActions {
    Blink(u32)
}

pub struct AbilityActionState {
    pub actions: VecDeque<AbilityActions>,
}

impl AbilityActionState {
    pub fn new(actions: Vec<AbilityActions>) -> Self {
        Self { actions: VecDeque::from(actions) }
    }

    fn next_action(&mut self) -> Transition {
        let Some(action) = self.actions.pop_front() else {
            return Transition::Pop(None);
        };

        match action {
            Blink(_range) => Transition::None
        }
    }
}

impl Phase for AbilityActionState {
    fn on_enter(&mut self, _world: &mut World, _payload: Option<Payload>) -> Transition {
        self.next_action()
    }

    fn on_resume(&mut self, _world: &mut World, _payload: Option<super::Payload>) -> Transition {
        self.next_action()
    }
}


