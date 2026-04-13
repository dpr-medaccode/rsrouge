pub trait TieneVida {
    fn get_vida(&self) -> i32;
    fn set_vida(&mut self, vida: i32);

    fn get_max_vida(&self) -> i32;
    fn set_max_vida(&mut self, vida: i32);

    fn get_defensa(&self) -> i32;
    fn set_defensa(&mut self, defensa: i32);

    fn esta_vivo(&self) -> bool {
        self.get_vida() > 0
    }

    fn calcular_danno(ataque: i32, defensa: i32) -> i32 {
        let danno = (ataque * ataque) / (ataque + defensa);
        danno.max(1) 
    }
}
