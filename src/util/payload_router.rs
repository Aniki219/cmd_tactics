use std::any::Any;

use tracing::warn;

use crate::phases::{Payload, Transition};

pub struct PayloadRouter {
    payload: Option<Payload>,
    result: Option<Transition>,
}

impl PayloadRouter {
    pub fn new(payload: Option<Payload>) -> Self {
        Self {
            payload,
            result: None,
        }
    }

    pub fn on_empty(mut self, f: impl FnOnce() -> Transition) -> Self {
        if self.result.is_none() && self.payload.is_none() {
            self.result = Some(f());
        }
        self
    }

    pub fn on<T: Any>(mut self, f: impl FnOnce(T) -> Transition) -> Self {
        if self.result.is_some() {
            return self;
        }
        let Some(p) = self.payload.take() else {
            return self;
        };
        match p.take::<T>() {
            Ok(v) => self.result = Some(f(v)),
            Err(p) => self.payload = Some(p),
        }
        self
    }

    // Not empty but not handled
    pub fn otherwise(self, f: impl FnOnce() -> Transition) -> Transition {
        self.result.unwrap_or_else(f)
    }

    pub fn warn_on_miss(self, phase_name: &str) -> Transition {
        // Extract the name first so `self` isn't partially moved before `otherwise`
        let payload_name = self
            .payload
            .as_ref()
            .map(|p| p.name())
            .unwrap_or("Unnamed Payload");

        self.result.unwrap_or_else(|| {
            warn!(
                "Phase {}: Received payload {} with no hook",
                phase_name, payload_name
            );
            Transition::None
        })
    }

}
