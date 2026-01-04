pub type Entity = u32;

pub struct IdGenerator {
    current: u32,
}

impl IdGenerator {
    pub fn new() -> Self {
        IdGenerator { current: 0 }
    }

    pub fn generate(&mut self) -> u32 {
        self.current = self.current + 1;
        self.current - 1
    }
}