use std::{fs, path::Path};

pub fn get_input_file(path: impl AsRef<Path>) -> &'static str {
    let p = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("inputs")
        .join(path);

    let s = fs::read_to_string(&p)
        .map_err(|e| format!("failed to read path {:?} {e}", p))
        .unwrap();

    Box::leak(s.trim().to_string().into_boxed_str())
}

pub struct Grid<T> {
    flat: Vec<T>,
    width: usize,
    height: usize,
}

impl<T> Grid<T> {
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            flat: Vec::new(),
            width,
            height,
        }
    }
}
