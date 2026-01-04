use std::{any::TypeId, collections::HashMap};

use crate::{component_pool::{Component, ComponentPool}, entity::{Entity, IdGenerator}};


pub struct ECS {
    id_generator: IdGenerator,
    component_pools: HashMap<TypeId, ComponentPool>,
}


impl ECS {
    pub fn new() -> Self {
        ECS {
            id_generator: IdGenerator::new(),
            component_pools: HashMap::new(),
        }
    }

    pub fn spawn(&mut self) -> Entity {
        self.id_generator.generate()
    }

    pub fn despawn(&mut self, entity: Entity) {
        self.component_pools
            .iter_mut()
            .for_each(|(_, pool)| pool.remove(entity));
    }

    pub fn add_component<T: Component + 'static>(&mut self, entity: Entity, component: T) {
        let pool = self.get_or_add_component_pool::<T>();
        pool.add(entity, Box::new(component));
    }

    pub fn remove_component<T: Component + 'static>(&mut self, entity: Entity) {
        let pool = self.get_or_add_component_pool::<T>();
        pool.remove(entity);
    }

    fn get_or_add_component_pool<T: Component + 'static>(&mut self) -> &mut ComponentPool {
        self.component_pools
            .entry(TypeId::of::<T>())
            .or_insert_with(|| ComponentPool::default())
    }

    pub fn query<T: Component + 'static>(&self) -> impl Iterator<Item = (Entity, &T)> {
        self.component_pools
            .get(&TypeId::of::<T>())
            .into_iter()
            .flat_map(|pool| {
                pool.entities
                    .iter()
                    .zip(pool.components.iter())
                    .filter_map(|(e, c)| c.as_any().downcast_ref::<T>().map(|t| (*e, t)))
            })
    }
}
