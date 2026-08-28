use serde::Deserialize;

#[derive(Debug, Deserialize, Clone)]
pub struct Entity {
    pub(crate) x: i32,
    pub(crate) y: i32,
    pub(crate) script: String,
}

#[derive(Debug, Deserialize)]
pub struct MapFile {
    pub height: usize,
    pub width: usize,
    pub map: Vec<u8>,
    pub entities: Vec<Entity>,
}
