use crate::vec3::{Vec3, dot, unit_vector};
use crate::scene::{Material, Axis};
use crate::parsing::parse_file_types::{ObjectConfig, vec3_from_cfg, color_to_vec3};
use crate::ray::Ray;
use crate::hit::HitRecord;

pub struct Sphere {
    pub center: Vec3,
    pub radius: u32,
    pub color: Vec3,
    pub material: Material,
    pub name: String,
}

impl Sphere {
    pub fn new(config_object: &ObjectConfig, act_count: u32) -> Sphere {
        let center: Vec3;
        let radius: u32;
        let color: Vec3 = color_to_vec3(&config_object.color);
        let material: Material;

        match &config_object.center {
            Some(center_cfg) => center = vec3_from_cfg(&center_cfg),
            None => {
                println!("Missing center for sphere");
                std::process::exit(84);
            }
        }

        match &config_object.r {
            Some(r) => radius = *r,
            None => {
                println!("Missing radius for sphere");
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

        Sphere {
            center: center,
            radius: radius,
            color: color,
            material: material,
            name: format!("Sphere_{}", act_count)
        }
    }

    pub fn hit(&self, r: &Ray) -> Option<HitRecord> {
        let oc = r.origin() - self.center;
        let a = dot(r.direction(), r.direction());
        let b = 2.0 * dot(oc, r.direction());
        let c = dot(oc, oc) - (self.radius * self.radius) as f64;
        let discriminant = b * b - 4.0 * a * c;

        if discriminant < 0.0 {
            return None;
        }

        let sqrt_d = discriminant.sqrt();
        let t = {
            let t1 = (-b - sqrt_d) / (2.0 * a);
            let t2 = (-b + sqrt_d) / (2.0 * a);
            if t1 > 1e-6 { t1 } else if t2 > 1e-6 { t2 } else { return None; }
        };

        let point = r.at(t);
        let normal = unit_vector(point - self.center);

        Some(HitRecord { t, point, normal, color: self.color, material: self.material.clone() })
    }

    pub fn move_obj(&mut self, axis: Axis, forward: bool) {
        let modifier = if forward {2.0} else {-2.0};
    
        match axis {
            Axis::X => self.center.modif_x(modifier),
            Axis::Y => self.center.modif_y(modifier),
            Axis::Z => self.center.modif_z(modifier),
        }
    }

    pub fn rotate_obj(&mut self, horizontal: bool, clockwise: bool) {
        let _ = horizontal;
        let _ = clockwise;
    }

    pub fn scale_obj(&mut self, up: bool) {
        if up {
            self.radius += 1;
        } else {
            if self.radius > 1 {
                self.radius -= 1;
            }
        }
    }

    pub fn get_name(&self) -> &str {
        &self.name
    }
}
