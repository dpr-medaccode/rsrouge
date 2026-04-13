use crate::{entidad::morfologia::Morfologia, objeto::equipable::slot::Slot};
use std::collections::HashMap;

pub struct Slime {
    slots: HashMap<Slot, u32>,
}

impl Slime {
    pub fn new() -> Self {
        Self {
            slots: HashMap::from([
                (Slot::Torso, 1),
            ]),
        }
    }
}

impl Morfologia for Slime {
    fn slots(&self) -> &HashMap<Slot, u32> {
        &self.slots
    }
}
