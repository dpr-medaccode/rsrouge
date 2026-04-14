use macroquad::prelude::rand;

pub struct Sala {
   pub x: usize,
   pub y: usize,
   pub ancho: usize,
   pub alto: usize,
   pub cortes: usize,
}

impl Sala {
    pub fn new(x: usize, y: usize, ancho: usize, alto: usize, cortes: usize) -> Sala {
        Sala {
            x,
            y,
            ancho,
            alto,
            cortes,
        }
    }

    pub fn new_aleatoria(mapa_ancho: usize, mapa_alto: usize) -> Sala {
        let ancho = rand::gen_range(4, 12);
        let alto = rand::gen_range(4, 12);
        let x = rand::gen_range(1, mapa_ancho - ancho - 1);
        let y = rand::gen_range(1, mapa_alto - alto - 1);
        let cortes = rand::gen_range(0, 3);
        Sala {
            x,
            y,
            ancho,
            alto,
            cortes,
        }
    }

    pub fn se_solapa(&self, otra: &Sala) -> bool {
        self.x < otra.x + otra.ancho
            && self.x + self.ancho > otra.x
            && self.y < otra.y + otra.alto
            && self.y + self.alto > otra.y
    }

    pub fn centro(&self) -> (usize, usize) {
        (self.x + self.ancho / 2, self.y + self.alto / 2)
    }
}
