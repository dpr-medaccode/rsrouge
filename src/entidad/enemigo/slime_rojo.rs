use crate::entidad::{enemigo::Enemigo, morfologia::Morfologia};

pub struct SlimeRojo{

    morfologia: Box<dyn Morfologia>
}

impl Enemigo for SlimeRojo {
    
}