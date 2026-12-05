use std::{fs, path::Path};

pub fn get_input_file(file_name: impl AsRef<Path>) -> &'static str {
    let p = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("inputs")
        .join(file_name);

    let s = fs::read_to_string(&p)
        .map_err(|e| format!("failed to read path {:?} {e}", p))
        .unwrap();

    Box::leak(s.trim().to_string().into_boxed_str())
}
