pub mod component_pool;
pub mod ecs;
pub mod entity;

use crate::ecs::ECS;
pub trait System {
    fn run(&self, ecs: &mut ECS);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::component_pool::Component;
    use std::any::Any;

    #[test]
    fn test_add_remove_component() {
        TestAddRemoveComponentSystem {}.run(&mut ECS::new());
    }

    #[test]
    fn test_despawn_component() {
        TestDespawnSystem {}.run(&mut ECS::new());
    }

    struct Position {
        pub x: u32,
        pub y: u32,
    }
    impl Component for Position {
        fn as_any(&self) -> &dyn Any {
            self
        }
    }

    struct TestAddRemoveComponentSystem {}
    impl System for TestAddRemoveComponentSystem {
        fn run(&self, ecs: &mut ECS) {
            let e = ecs.spawn();
            ecs.add_component(e, Position { x: 1, y: 20 });
            assert_eq!(ecs.query::<Position>().count(), 1);
            assert_eq!(ecs.query::<Position>().next().unwrap().1.x, 1);
            assert_eq!(ecs.query::<Position>().next().unwrap().1.y, 20);
            ecs.remove_component::<Position>(e);
            assert_eq!(ecs.query::<Position>().count(), 0);
        }
    }

    struct TestDespawnSystem {}
    impl System for TestDespawnSystem {
        fn run(&self, ecs: &mut ECS) {
            let e = ecs.spawn();
            ecs.add_component(e, Position { x: 1, y: 20 });
            assert_eq!(ecs.query::<Position>().count(), 1);
            ecs.despawn(e);
            assert_eq!(ecs.query::<Position>().count(), 0);
        }
    }
}
