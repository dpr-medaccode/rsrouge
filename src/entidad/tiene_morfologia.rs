use std::collections::HashMap;

use crate::{
    entidad::morfologia::Morfologia,
    objeto::equipable::{Equipable, slot::Slot},
};

pub trait TieneMorfologia {
    
    fn get_morfologia(&self) -> &dyn Morfologia;
    fn set_morfologia(&mut self, morfologia: Box<dyn Morfologia>);

    fn get_equipado(&self) -> &HashMap<Slot, Vec<Box<dyn Equipable>>>;
    fn get_equipado_mut(&mut self) -> &mut HashMap<Slot, Vec<Box<dyn Equipable>>>;

    fn equipar(&mut self, item: Box<dyn Equipable>) -> Result<(), String> {

        let slot = item.slot();
        let capacidad = self.get_morfologia().get_cantidad(&slot);
        let ocupados = self
            .get_equipado()
            .get(&slot)
            .map(|v| v.len() as u32)
            .unwrap_or(0);

        if ocupados >= capacidad {
            return Err(format!(
                "Slot {:?} lleno ({}/{})",
                slot, ocupados, capacidad
            ));
        }

        self.get_equipado_mut()
            .entry(slot)
            .or_insert_with(Vec::new)
            .push(item);

        Ok(())
    }

    fn desequipar(&mut self, slot: &Slot) -> Option<Box<dyn Equipable>> {
        self.get_equipado_mut().get_mut(slot)?.pop() 
    }

    fn slots_libres(&self, slot: &Slot) -> u32 {
        let capacidad = self.get_morfologia().get_cantidad(slot);
        let ocupados = self
            .get_equipado()
            .get(slot)
            .map(|v| v.len() as u32)
            .unwrap_or(0);
        
        capacidad.saturating_sub(ocupados)
    }
}
