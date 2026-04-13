pub mod humanoide;
pub mod slime;
pub mod rey_rata;
pub mod rata;
pub mod estrella;
pub mod dragon;
pub mod cuadrupedo;
mod centauro;
pub mod ave;

use std::collections::HashMap;

use crate::objeto::equipable::slot::Slot;

pub trait Morfologia {

    fn slots(&self) -> &HashMap<Slot, u32>;

    fn get_cantidad(&self, slot: &Slot) -> u32 {
        *self.slots().get(slot).unwrap_or(&0)
    }

    fn puede_equipar(&self, slot: &Slot) -> bool {
        self.get_cantidad(slot) > 0
    }
    
}