use crate::{entidad::morfologia::Morfologia, objeto::equipable::slot::Slot};
use std::collections::HashMap;

pub struct Rata {
    slots: HashMap<Slot, u32>,
}

impl Rata {
    pub fn new() -> Self {
        Self {
            slots: HashMap::from([
                (Slot::Torso, 1),
                (Slot::Cola, 1)
            ]),
        }
    }
}

impl Morfologia for Rata {
    fn slots(&self) -> &HashMap<Slot, u32> {
        &self.slots
    }
}
