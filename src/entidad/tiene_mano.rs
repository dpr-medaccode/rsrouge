use crate::objeto::{usable::Usable};

pub trait TieneMano{

    fn get_mano(&self) -> &dyn Usable;
    fn set_mano(&mut self, morfologia: Box<dyn Usable>);

}