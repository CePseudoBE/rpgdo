use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct MapFile {
    pub height: usize,
    pub width: usize,
    pub map: Vec<u32>,
}
