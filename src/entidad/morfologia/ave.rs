use crate::{entidad::morfologia::Morfologia, objeto::equipable::slot::Slot};
use std::collections::HashMap;

pub struct Ave {
    slots: HashMap<Slot, u32>,
}

impl Ave {
    pub fn new() -> Self {
        Self {
            slots: HashMap::from([
                (Slot::Pierna, 2),
                (Slot::Alas, 1)
            ]),
        }
    }
}

impl Morfologia for Ave {
    fn slots(&self) -> &HashMap<Slot, u32> {
        &self.slots
    }
}
