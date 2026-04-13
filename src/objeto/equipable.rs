pub mod slot;

use crate::objeto::{Objeto, equipable::slot::Slot};

pub trait Equipable: Objeto {

    fn slot(&self) -> Slot;
    
}
