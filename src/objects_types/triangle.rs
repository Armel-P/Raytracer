use crate::vec3::{Vec3, dot, unit_vector, cross, rotate_around_z, rotate_around_x};
use crate::scene::{Material, Axis};
use crate::parsing::parse_file_types::{ObjectConfig, vec3_from_cfg, color_to_vec3};
use crate::ray::Ray;
use crate::hit::HitRecord;

pub struct Triangle {
    pub v0: Vec3,
    pub v1: Vec3,
    pub v2: Vec3,
    pub color: Vec3,
    pub material: Material,
    pub name: String,
}

impl Triangle {
    pub fn new(config_object: &ObjectConfig, act_count: u32) -> Triangle {
        let v0: Vec3;
        let v1: Vec3;
        let v2: Vec3;
        let color: Vec3 = color_to_vec3(&config_object.color);
        let material: Material;

        match &config_object.center {
            Some(v0_cfg) => v0 = vec3_from_cfg(&v0_cfg),
            None => {
                println!("Missing center (v0) for triangle");
                std::process::exit(84);
            }
        }

        match &config_object.v1 {
            Some(v1_cfg) => v1 = vec3_from_cfg(&v1_cfg),
            None => {
                println!("Missing v1 for triangle");
                std::process::exit(84);
            }
        }

        match &config_object.v2 {
            Some(v2_cfg) => v2 = vec3_from_cfg(&v2_cfg),
            None => {
                println!("Missing v2 for triangle");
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

        Triangle {
            v0: v0,
            v1: v1,
            v2: v2,
            color: color,
            material: material,
            name: format!("Triangle_{}", act_count)
        }
    }

    pub fn hit(&self, r: &Ray) -> Option<HitRecord> {
        let epsilon = 1e-6;

        let edge1 = self.v1 - self.v0;
        let edge2 = self.v2 - self.v0;
        let ray_cross_edge2 = cross(r.direction(), edge2);
        let det = dot(edge1, ray_cross_edge2);

        if det.abs() < epsilon {
            return None;
        }

        let inv_det = 1.0 / det;
        let oc = r.origin() - self.v0;
        let u = inv_det * dot(oc, ray_cross_edge2);

        if u < 0.0 || u > 1.0 {
            return None;
        }

        let oc_cross_edge1 = cross(oc, edge1);
        let v = inv_det * dot(r.direction(), oc_cross_edge1);

        if v < 0.0 || u + v > 1.0 {
            return None;
        }

        let t = inv_det * dot(edge2, oc_cross_edge1);

        if t < epsilon {
            return None;
        }

        let point = r.at(t);
        let normal = unit_vector(cross(edge1, edge2));

        Some(HitRecord { t, point, normal, color: self.color, material: self.material.clone() })
    }

    pub fn move_obj(&mut self, axis: Axis, forward: bool) {
        let modifier = if forward { 2.0 } else { -2.0 };

        match axis {
            Axis::X => {
                self.v0.modif_x(modifier);
                self.v1.modif_x(modifier);
                self.v2.modif_x(modifier);
            },
            Axis::Y => {
                self.v0.modif_y(modifier);
                self.v1.modif_y(modifier);
                self.v2.modif_y(modifier);
            },
            Axis::Z => {
                self.v0.modif_z(modifier);
                self.v1.modif_z(modifier);
                self.v2.modif_z(modifier);
            },
        }
    }

    pub fn rotate_obj(&mut self, horizontal: bool, clockwise: bool) {
        let angle = if clockwise { 3.0_f64.to_radians() } else { -3.0_f64.to_radians() };
        let center = (self.v0 + self.v1 + self.v2) * (1.0 / 3.0);

        let v0_rel = self.v0 - center;
        let v1_rel = self.v1 - center;
        let v2_rel = self.v2 - center;

        let (v0_rot, v1_rot, v2_rot) = if horizontal {
            (
                rotate_around_z(v0_rel, angle),
                rotate_around_z(v1_rel, angle),
                rotate_around_z(v2_rel, angle),
            )
        } else {
            (
                rotate_around_x(v0_rel, -angle),
                rotate_around_x(v1_rel, -angle),
                rotate_around_x(v2_rel, -angle),
            )
        };

        self.v0 = center + v0_rot;
        self.v1 = center + v1_rot;
        self.v2 = center + v2_rot;
    }

    pub fn scale_obj(&mut self, up: bool) {
        let center = (self.v0 + self.v1 + self.v2) * (1.0 / 3.0);
        let scale_factor = if up { 1.1 } else { 0.9 };

        self.v0 = center + (self.v0 - center) * scale_factor;
        self.v1 = center + (self.v1 - center) * scale_factor;
        self.v2 = center + (self.v2 - center) * scale_factor;
    }

    pub fn sdf(&self, point: Vec3) -> f64 {
        let pa = point - self.v0;
        let ba = self.v1 - self.v0;
        let cb = self.v2 - self.v1;
        let ac = self.v0 - self.v2;

        let ba_len = ba.length();
        let cb_len = cb.length();
        let ac_len = ac.length();

        let s = (dot(ba, pa) / (ba_len * ba_len)).max(0.0).min(1.0);
        let t = (dot(cb, point - self.v1) / (cb_len * cb_len)).max(0.0).min(1.0);
        let u = (dot(ac, point - self.v2) / (ac_len * ac_len)).max(0.0).min(1.0);

        let closest = if s > 0.0 && s < 1.0 {
            self.v0 + ba * s
        } else if t > 0.0 && t < 1.0 {
            self.v1 + cb * t
        } else if u > 0.0 && u < 1.0 {
            self.v2 + ac * u
        } else {
            self.v0
        };

        (point - closest).length()
    }

    pub fn get_name(&self) -> &str {
        &self.name
    }
}
