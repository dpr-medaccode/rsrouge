use crate::mapa::Mapa;


mod lugar;
pub mod mapa;

fn main() {
    println!("{:?}",Mapa::new(80, 80,20));
}
