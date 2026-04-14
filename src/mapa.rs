pub mod sala;

use core::fmt;

use crate::mapa::sala::Sala;

#[derive(Debug)]
pub enum TipoCelda {
    Suelo,
    Muro,
}

pub struct Mapa {
    pub celdas: Vec<Vec<TipoCelda>>,
    pub salas: Vec<Sala>,
    pub alto: usize,
    pub ancho: usize,
}

impl Mapa {
    pub fn new(alto: usize, ancho: usize, cantidad_salas: i32) -> Mapa {
        let mut mapa = Mapa::new_vacio(alto, ancho);

        let salas = Mapa::annadir_salas_aleatorias(&mapa, cantidad_salas);
        mapa.salas = salas;

        mapa.grabar_salas();

        mapa
    }

    pub fn new_vacio(alto: usize, ancho: usize) -> Mapa {
        let mut celdas: Vec<Vec<TipoCelda>> = Vec::new();

        for _i in 0..alto {
            let mut fila: Vec<TipoCelda> = Vec::new();

            for _j in 0..ancho {
                fila.push(TipoCelda::Muro);
            }

            celdas.push(fila);
        }

        Mapa {
            celdas,
            alto,
            ancho,
            salas: Vec::new(),
        }
    }

    pub fn annadir_salas_aleatorias(mapa: &Mapa, cantidad: i32) -> Vec<Sala> {
        let mut salas: Vec<Sala> = Vec::new();

        for _ in 0..cantidad {
            let mut colocada = false;
            let mut intentos = 0;

            while !colocada {
                let sala = Sala::new_aleatoria(mapa.ancho, mapa.alto);

                if !salas.iter().any(|s| s.se_solapa(&sala)) {
                    salas.push(sala);
                    colocada = true
                }

                intentos += 1;

                if intentos > 10 {
                    colocada = true
                }
            }
        }

        salas
    }

    fn grabar_salas(&mut self) {
        for sala in &self.salas {
            let y = sala.y;
            let x = sala.x;
            let alto = sala.alto;
            let ancho = sala.ancho;

            let corte = sala.cortes;

            for i in y..y + alto {

                for j in x..x + ancho {
                    self.celdas[i][j] = TipoCelda::Suelo
                }

            }
        }
    }

    fn grabar_pasillos(&mut self, Conexiones: i32) {}
}

impl fmt::Debug for Mapa {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "Mapa {}x{}:", self.alto, self.ancho)?;

        for fila in &self.celdas {
            for celda in fila {
                let simbolo = match celda {
                    TipoCelda::Suelo => ' ',
                    TipoCelda::Muro => '#',
                };

                write!(f, "{}", simbolo)?;
            }

            writeln!(f)?;
        }

        Ok(())
    }
}
