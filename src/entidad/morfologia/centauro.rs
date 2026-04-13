use crate::{entidad::morfologia::Morfologia, objeto::equipable::slot::Slot};
use std::collections::HashMap;

pub struct Centauro {
    slots: HashMap<Slot, u32>,
}

impl Centauro {
    pub fn new() -> Self {
        Self {
            slots: HashMap::from([
                (Slot::Torso, 2),
                (Slot::Cabeza, 1),
                (Slot::Pierna, 4),
                (Slot::Cola, 1),
                (Slot::Mano, 2),
            ]),
        }
    }
}

impl Morfologia for Centauro {
    fn slots(&self) -> &HashMap<Slot, u32> {
        &self.slots
    }
}
