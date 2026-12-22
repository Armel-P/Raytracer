use crate::vec3::Vec3;
use crate::scene::{Material, Axis};
use crate::parsing::parse_file_types::{ObjectConfig, color_to_vec3};
use crate::ray::Ray;
use crate::hit::HitRecord;

pub struct Plane {
    pub axis: Axis,
    pub position: f64,
    pub color: Vec3,
    pub material: Material,
    pub name: String,
}

impl Plane {
    pub fn new(config_object: &ObjectConfig, act_count: u32) -> Plane {
        let axis: Axis;
        let position: f64;
        let color: Vec3 = color_to_vec3(&config_object.color);
        let material: Material;

        match &config_object.axis {
            Some(a) => match a.as_str() {
                "X" => axis = Axis::X,
                "Y" => axis = Axis::Y,
                "Z" => axis = Axis::Z,
                _ => {
                    println!("Unknown axis for plane: {}", a);
                    std::process::exit(84);
                }
            },
            None => {
                println!("Missing axis for plane");
                std::process::exit(84);
            }
        }

        match &config_object.position {
            Some(p) => position = *p as f64,
            None => {
                println!("Missing position for plane");
                std::process::exit(84);
            }
        }

        match config_object.material.as_str() {
            "flat" => material = Material::Flat,
            "glass" => material = Material::Glass { ior: 1.5 },
            "mirror" => material = Material::Mirror { reflectivity: 0.95 },
            _ => {
                println!("Unknown material: {}", config_object.material);
                std::process::exit(84);
            }
        }

        Plane { axis, position, color, material, name: format!("Plane_{}", act_count) }
    }

    pub fn hit(&self, r: &Ray) -> Option<HitRecord> {
        let (origin_axis, direction_axis) = match self.axis {
            Axis::X => (r.origin().x(), r.direction().x()),
            Axis::Y => (r.origin().y(), r.direction().y()),
            Axis::Z => (r.origin().z(), r.direction().z()),
        };

        if direction_axis.abs() < 1e-6 || direction_axis > 0.0 {
            return None;
        }
        
        let t = (self.position - origin_axis) / direction_axis;
        if t <= 0.0 {
            return None;
        }

        let normal = match self.axis {
            Axis::X => Vec3::new(1.0, 0.0, 0.0),
            Axis::Y => Vec3::new(0.0, 1.0, 0.0),
            Axis::Z => Vec3::new(0.0, 0.0, 1.0),
        };

        Some(HitRecord { t, point: r.at(t), normal, color: self.color, material: self.material.clone() })
    }

    pub fn move_obj(&mut self, axis: Axis, forward: bool) {
        let _ = axis;
        let _ = forward;
    }

    pub fn rotate_obj(&mut self, horizontal: bool, clockwise: bool) {
        let _ = horizontal;
        let _ = clockwise;
    }

    pub fn scale_obj(&mut self, up: bool) {
        let _ = up;
    }

    pub fn get_name(&self) -> &str {
        &self.name
    }
}
