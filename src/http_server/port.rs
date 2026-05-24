use std::num::NonZeroU16;

#[derive(Debug)]
pub struct Port(NonZeroU16);

impl Port {
    pub fn new(port: u16) -> Self {
        assert!(port != 0, "Port must be non-zero");
        Port(NonZeroU16::new(port).unwrap())
    }

    pub fn get(&self) -> NonZeroU16 {
        self.0
    }
}
