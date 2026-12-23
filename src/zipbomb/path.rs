use std::path::Path;

pub enum Naming {
    Uuid,
    Simple,
    Original(String),
}

impl Naming {
    pub fn generate(&self, nth: usize) -> String {
        match self {
            Self::Uuid => Self::new_uuid(),
            Self::Simple => Self::new_simple(nth),
            Self::Original(ori) => Self::new_original(ori, nth),
            _ => Self::new_simple(nth)
        }
    }

    pub fn new_uuid() -> String {
        todo!()
    }

    pub fn new_simple(nth: usize) -> String {
        nth.to_string()
    }

    pub fn new_original(original: &str, nth: usize) -> String {
        format!("{}({})", original, nth)
    }
}