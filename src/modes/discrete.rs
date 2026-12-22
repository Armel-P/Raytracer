use crate::parsing::parse_file::{parse_file};
use crate::ppm::write_file;

use std::path::Path;

pub fn discrete_mode(yaml_path: String) -> i32 {
    let mut scene = match parse_file(&yaml_path) {
        Ok(scene) => scene,
        Err(_) => return 84,
    };

    let output_path = match Path::new(&yaml_path).file_stem() {
        Some(stem) => format!("output/{}.ppm", stem.to_string_lossy()),
        None => "output/output.ppm".to_string(),
    };

    scene.render();

    if write_file(output_path, &scene).is_err() {
        return 84;
    }
    return 0;
}
