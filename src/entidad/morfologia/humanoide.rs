use crate::{entidad::morfologia::Morfologia, objeto::equipable::slot::Slot};
use std::collections::HashMap;

pub struct Humanoide {
    slots: HashMap<Slot, u32>,
}

impl Humanoide {
    pub fn new() -> Self {
        Self {
            slots: HashMap::from([
                (Slot::Torso, 1),
                (Slot::Cabeza, 1),
                (Slot::Mano, 2),
                (Slot::Pierna, 2),
            ]),
        }
    }
}

impl Morfologia for Humanoide {
    fn slots(&self) -> &HashMap<Slot, u32> {
        &self.slots
    }
}
