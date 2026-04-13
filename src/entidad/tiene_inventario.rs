use crate::objeto::inventario::Inventario;

pub trait TieneInvetario {

    fn get_inventario(&self) -> &Inventario;
    fn set_inventario(&mut self, inventario: Inventario);

}
