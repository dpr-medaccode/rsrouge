use crate::{entidad::morfologia::Morfologia, objeto::equipable::slot::Slot};
use std::collections::HashMap;

pub struct Dragon {
    slots: HashMap<Slot, u32>,
}

impl Dragon {
    pub fn new() -> Self {
        Self {
            slots: HashMap::from([
                (Slot::Torso, 1),
                (Slot::Cabeza, 1),
                (Slot::Pierna, 4),
                (Slot::Alas, 1),
                (Slot::Cola, 1)
            ]),
        }
    }
}

impl Morfologia for Dragon {
    fn slots(&self) -> &HashMap<Slot, u32> {
        &self.slots
    }
}
