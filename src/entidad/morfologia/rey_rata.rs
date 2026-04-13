use crate::{entidad::morfologia::Morfologia, objeto::equipable::slot::Slot};
use std::collections::HashMap;

pub struct ReyRata {
    slots: HashMap<Slot, u32>,
}

impl ReyRata {
    pub fn new() -> Self {
        Self {
            slots: HashMap::from([
                (Slot::Torso, 6),
                (Slot::Cola, 6)
            ]),
        }
    }
}

impl Morfologia for ReyRata {
    fn slots(&self) -> &HashMap<Slot, u32> {
        &self.slots
    }
}
