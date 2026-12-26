#[derive(Default, Clone, Copy, Debug, PartialEq)]
#[repr(u8)]
pub enum Target {
    #[default]
    Both,
    Graphic,
    Number,
}

impl Target {
    pub fn from_index(index: usize) -> Self {
        match index {
            1 => Self::Graphic,
            2 => Self::Number,
            _ => Self::Both,
        }
    }
}
