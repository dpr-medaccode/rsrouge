pub mod enemigo;
pub mod jugador;
pub mod morfologia;
pub mod tiene_inventario;
pub mod tiene_lugar;
pub mod tiene_mano;
pub mod tiene_morfologia;
pub mod tiene_vida;

use crate::entidad::{
    tiene_inventario::TieneInvetario, tiene_lugar::TieneLugar, tiene_mano::TieneMano,
    tiene_morfologia::TieneMorfologia, tiene_vida::TieneVida,
};

pub trait Entidad: TieneInvetario + TieneLugar + TieneMano + TieneMorfologia + TieneVida {

    

}
