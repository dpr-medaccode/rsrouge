use crate::lugar::Lugar;

pub trait TieneLugar {

    fn get_lugar(&self) -> &Lugar;
    fn set_lugar(&mut self, lugar: Lugar);

}
