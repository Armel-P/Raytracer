use crate::vec3::{Vec3, dot, unit_vector, rotate_around_x, rotate_around_z};
use crate::scene::{Material, Axis};
use crate::parsing::parse_file_types::{ObjectConfig, vec3_from_cfg, color_to_vec3};
use crate::ray::Ray;
use crate::hit::HitRecord;

pub struct Cylinder {
    pub center: Vec3,
    pub axis: Vec3,
    pub radius: f64,
    pub height: Option<f64>,
    pub color: Vec3,
    pub material: Material,
    pub name: String,
}

impl Cylinder {
    pub fn new(config_object: &ObjectConfig, act_count: u32) -> Cylinder {
        let center = match &config_object.center {
            Some(c) => vec3_from_cfg(c),
            None => {
                println!("Missing center for cylinder");
                std::process::exit(84);
            }
        };

        let axis_raw = match &config_object.direction {
            Some(d) => vec3_from_cfg(d),
            None => Vec3::new(0.0, 0.0, 1.0),
        };
        if axis_raw.length() < 1e-9 {
            println!("Cylinder direction must be non-zero");
            std::process::exit(84);
        }
        let axis = unit_vector(axis_raw);

        let radius = match &config_object.r {
            Some(r) => *r as f64,
            None => {
                println!("Missing radius for cylinder");
                std::process::exit(84);
            }
        };

        let height = config_object.height;
        let color = color_to_vec3(&config_object.color);
        let material = match config_object.material.as_str() {
            "flat" => Material::Flat,
            "glass" => Material::Glass { ior: 1.5 },
            "mirror" => Material::Mirror { reflectivity: 0.95 },
            _ => {
                println!("Unknown material: {}", config_object.material);
                std::process::exit(84);
            }
        };

        Cylinder { center, axis, radius, height, color, material, name: format!("Cylinder_{}", act_count) }
    }

    pub fn hit(&self, r: &Ray) -> Option<HitRecord> {
        let oc = r.origin() - self.center;
        let d = r.direction();
        let d_a = dot(d, self.axis);
        let oc_a = dot(oc, self.axis);
        let dp = d - self.axis * d_a;
        let ocp = oc - self.axis * oc_a;

        let a = dot(dp, dp);
        let b = 2.0 * dot(dp, ocp);
        let c = dot(ocp, ocp) - self.radius * self.radius;

        let mut best: Option<(f64, Vec3)> = None;

        if a.abs() > 1e-9 {
            let disc = b * b - 4.0 * a * c;
            if disc >= 0.0 {
                let sq = disc.sqrt();
                let t1 = (-b - sq) / (2.0 * a);
                let t2 = (-b + sq) / (2.0 * a);
                for &t in &[t1, t2] {
                    if t <= 1e-6 {
                        continue;
                    }
                    let p = r.at(t);
                    let h_p = dot(p - self.center, self.axis);
                    if let Some(h) = self.height {
                        if h_p < 0.0 || h_p > h {
                            continue;
                        }
                    }
                    let radial = (p - self.center) - self.axis * h_p;
                    let normal = unit_vector(radial);
                    best = Some((t, normal));
                    break;
                }
            }
        }

        if let Some(h) = self.height {
            let caps: [(Vec3, Vec3); 2] = [
                (self.center, -self.axis),
                (self.center + self.axis * h, self.axis),
            ];
            for (plane_point, plane_normal) in caps.iter() {
                let denom = dot(d, *plane_normal);
                if denom.abs() < 1e-9 {
                    continue;
                }
                let t = dot(*plane_point - r.origin(), *plane_normal) / denom;
                if t <= 1e-6 {
                    continue;
                }
                let p = r.at(t);
                let v = p - self.center;
                let h_p = dot(v, self.axis);
                let radial = v - self.axis * h_p;
                if radial.length_squared() > self.radius * self.radius {
                    continue;
                }
                if best.map_or(true, |(bt, _)| t < bt) {
                    best = Some((t, *plane_normal));
                }
            }
        }

        best.map(|(t, normal)| HitRecord {
            t,
            point: r.at(t),
            normal,
            color: self.color,
            material: self.material.clone(),
        })
    }

    pub fn move_obj(&mut self, axis: Axis, forward: bool) {
        let modifier = if forward { 2.0 } else { -2.0 };
        match axis {
            Axis::X => self.center.modif_x(modifier),
            Axis::Y => self.center.modif_y(modifier),
            Axis::Z => self.center.modif_z(modifier),
        }
    }

    pub fn rotate_obj(&mut self, horizontal: bool, clockwise: bool) {
        let angle = if clockwise { 3.0_f64.to_radians() } else { -3.0_f64.to_radians() };
        let rotated = if horizontal {
            rotate_around_z(self.axis, angle)
        } else {
            rotate_around_x(self.axis, -angle)
        };
        self.axis = unit_vector(rotated);
    }

    pub fn scale_obj(&mut self, up: bool) {
        if up {
            self.radius += 1.0;
            if let Some(ref mut h) = self.height {
                *h += 1.0;
            }
        } else if self.radius > 1.0 {
            self.radius -= 1.0;
            if let Some(ref mut h) = self.height {
                *h -= 1.0;
            }
        }
    }

    pub fn get_name(&self) -> &str {
        &self.name
    }
}
