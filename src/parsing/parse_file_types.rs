use serde::Deserialize;
use crate::vec3::Vec3;

#[derive(Deserialize)]
pub struct Config {
    pub camera: CameraConfig,
    pub lights: LightConfig,
    pub objects: Vec<ObjectConfig>,
    pub add_scenes: AdditionalScenes,
}

#[derive(Deserialize)]
pub struct Vec3Config {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

#[derive(Deserialize)]
pub struct ColorConfig {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

#[derive(Deserialize)]
pub struct ColorPointConfig {
    pub pos: Vec3Config,
    pub col: ColorConfig,
}

#[derive(Deserialize)]
pub struct Resolution {
    pub width: u32,
    pub height: u32,
}

#[derive(Deserialize)]
pub struct CameraConfig {
    pub resolution: Resolution,
    pub position: Vec3Config,
    pub rotation: Vec3Config,
    pub field_of_view: f64,
}

#[derive(Deserialize)]
pub struct LightConfig {
    pub ambient: f64,
    pub diffuse: f64,
    pub points: Vec<ColorPointConfig>,
    pub directional: Vec<ColorPointConfig>,
}

#[derive(Deserialize)]
pub struct ObjectConfig {
    pub object_type: String,
    pub center: Option<Vec3Config>,
    pub r: Option<u32>,
    pub axis: Option<String>,
    pub position: Option<i32>,
    pub direction: Option<Vec3Config>,
    pub height: Option<f64>,
    pub angle: Option<f64>,
    pub v1: Option<Vec3Config>,
    pub v2: Option<Vec3Config>,
    pub color: ColorConfig,
    pub texture: String,
    pub material: String,
}

#[derive(Deserialize)]
pub struct AdditionalScenes {
    pub scenes: Vec<String>,
}

pub struct ObjectCount {
    pub sphere: u32,
    pub plane: u32,
    pub cylinder: u32,
    pub cone: u32,
    pub triangle: u32,
}

impl ObjectCount {
    pub fn next(&mut self, ty: &str) -> u32 {
        match ty {
            "sphere" => {
                self.sphere += 1;
                self.sphere
            },
            "plane" => {
                self.plane += 1;
                self.plane
            },
            "cylinder" | "limited_cylinder" => {
                self.cylinder += 1;
                self.cylinder
            },
            "cone" | "limited_cone" => {
                self.cone += 1;
                self.cone
            },
            "triangle" => {
                self.triangle += 1;
                self.triangle
            },
            _ => {0},
        }
    }
}

pub fn vec3_from_cfg(v: &Vec3Config) -> Vec3 {
    Vec3::new(v.x, v.y, v.z)
}

pub fn color_to_vec3(c: &ColorConfig) -> Vec3 {
    Vec3::new(c.r as f64 / 255.0, c.g as f64 / 255.0, c.b as f64 / 255.0)
}
