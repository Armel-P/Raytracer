use crate::vec3::{Vec3};
use crate::parsing::parse_file_types::{LightConfig, vec3_from_cfg, color_to_vec3};

pub struct LightColor {
    pub pos: Vec3,
    pub col: Vec3,
}

pub struct Light {
    pub ambient: f64,
    pub diffuse: f64,
    pub light_points: Vec<LightColor>,
    pub directional_lights: Vec<LightColor>,
}

impl Light {
    pub fn new(light: &LightConfig) -> Light {
        let light_points: Vec<LightColor> = light.points.iter().map(|p| LightColor { pos: vec3_from_cfg(&p.pos), col: color_to_vec3(&p.col) }).collect();
        let directional_lights: Vec<LightColor> = light.directional.iter().map(|d| LightColor { pos: vec3_from_cfg(&d.pos), col: color_to_vec3(&d.col) }).collect();

        Light { ambient: light.ambient, diffuse: light.diffuse, light_points: light_points, directional_lights: directional_lights }
    }
}
