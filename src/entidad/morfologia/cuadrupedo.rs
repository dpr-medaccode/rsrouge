use crate::{entidad::morfologia::Morfologia, objeto::equipable::slot::Slot};
use std::collections::HashMap;

pub struct Cuadrupedo {
    slots: HashMap<Slot, u32>,
}

impl Cuadrupedo {
    pub fn new() -> Self {
        Self {
            slots: HashMap::from([
                (Slot::Torso, 1),
                (Slot::Cabeza, 1),
                (Slot::Pierna, 4),
                (Slot::Cola, 1)
            ]),
        }
    }
}

impl Morfologia for Cuadrupedo {
    fn slots(&self) -> &HashMap<Slot, u32> {
        &self.slots
    }
}
