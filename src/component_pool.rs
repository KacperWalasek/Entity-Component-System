use crate::entity::Entity;
use std::any::Any;

pub trait Component: Any {
    fn as_any(&self) -> &dyn Any;
}

#[derive(Default)]
pub struct ComponentPool {
    pub components: Vec<Box<dyn Component>>,
    pub entities: Vec<Entity>,
}

impl ComponentPool {
    pub fn add(&mut self, entity: Entity, component: Box<dyn Component>) {
        self.components.push(component);
        self.entities.push(entity);
    }

    pub fn remove(&mut self, entity: Entity) {
        self.entities
            .iter()
            .position(|&x| x == entity)
            .inspect(|&i| self.remove_at(i));
    }

    fn remove_at(&mut self, index: usize) {
        self.entities.remove(index);
        self.components.remove(index);
    }
}
