use crate::mapa::celda::Celda;

mod celda;

struct Mapa{

    celdas: Vec<Vec<Box<dyn Celda>>>

}