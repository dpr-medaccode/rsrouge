use crate::objeto::Objeto;

pub struct Inventario {
    objetos: Vec<Box<dyn Objeto>>,
    limite: usize,
}

impl Inventario {
    pub fn new(limite: usize) -> Self {
        Inventario {
            objetos: Vec::new(),
            limite,
        }
    }

    pub fn agregar(&mut self, objeto: Box<dyn Objeto>) -> bool {
        if self.objetos.len() < self.limite {
            self.objetos.push(objeto);
            true
        } else {
            false
        }
    }

    pub fn quitar(&mut self, index: usize) -> Option<Box<dyn Objeto>> {
        if index < self.objetos.len() {
            Some(self.objetos.remove(index))
        } else {
            None
        }
    }

    pub fn esta_lleno(&self) -> bool {
        self.objetos.len() >= self.limite
    }
    
}
