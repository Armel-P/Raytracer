use crate::vec3::{Vec3, dot, unit_vector, rotate_around_x, rotate_around_z};
use crate::scene::{Material, Axis};
use crate::parsing::parse_file_types::{ObjectConfig, vec3_from_cfg, color_to_vec3};
use crate::ray::Ray;
use crate::hit::HitRecord;

pub struct Cone {
    pub center: Vec3,
    pub axis: Vec3,
    pub angle: f64,
    pub height: Option<f64>,
    pub color: Vec3,
    pub material: Material,
    pub name: String,
}

impl Cone {
    pub fn new(config_object: &ObjectConfig, act_count: u32) -> Cone {
        let center = match &config_object.center {
            Some(c) => vec3_from_cfg(c),
            None => {
                println!("Missing apex (center) for cone");
                std::process::exit(84);
            }
        };

        let axis_raw = match &config_object.direction {
            Some(d) => vec3_from_cfg(d),
            None => Vec3::new(0.0, 0.0, 1.0),
        };
        if axis_raw.length() < 1e-9 {
            println!("Cone direction must be non-zero");
            std::process::exit(84);
        }
        let axis = unit_vector(axis_raw);

        let angle_deg = match config_object.angle {
            Some(a) => a,
            None => {
                println!("Missing angle for cone");
                std::process::exit(84);
            }
        };
        if angle_deg <= 0.0 || angle_deg >= 90.0 {
            println!("Cone angle must be in (0, 90) degrees");
            std::process::exit(84);
        }
        let angle = angle_deg.to_radians();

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

        Cone { center, axis, angle, height, color, material, name: format!("Cone_{}", act_count) }
    }

    pub fn hit(&self, r: &Ray) -> Option<HitRecord> {
        let co = r.origin() - self.center;
        let d = r.direction();
        let d_a = dot(d, self.axis);
        let co_a = dot(co, self.axis);
        let cos_a = self.angle.cos();
        let sin_a = self.angle.sin();
        let cos2 = cos_a * cos_a;

        let a = d_a * d_a - cos2 * dot(d, d);
        let b = 2.0 * (d_a * co_a - cos2 * dot(d, co));
        let c = co_a * co_a - cos2 * dot(co, co);

        let mut best: Option<(f64, Vec3)> = None;

        if a.abs() > 1e-9 {
            let disc = b * b - 4.0 * a * c;
            if disc >= 0.0 {
                let sq = disc.sqrt();
                let r1 = (-b - sq) / (2.0 * a);
                let r2 = (-b + sq) / (2.0 * a);
                let t_near = r1.min(r2);
                let t_far = r1.max(r2);
                for &t in &[t_near, t_far] {
                    if t <= 1e-6 {
                        continue;
                    }
                    let p = r.at(t);
                    let v = p - self.center;
                    let h_p = dot(v, self.axis);
                    if h_p <= 0.0 {
                        continue;
                    }
                    if let Some(h) = self.height {
                        if h_p > h {
                            continue;
                        }
                    }
                    let radial = v - self.axis * h_p;
                    let r_len = radial.length();
                    let r_unit = if r_len > 1e-9 {
                        radial / r_len
                    } else {
                        Vec3::new(0.0, 0.0, 0.0)
                    };
                    let normal = unit_vector(r_unit * cos_a - self.axis * sin_a);
                    best = Some((t, normal));
                    break;
                }
            }
        }

        if let Some(h) = self.height {
            let base_radius = h * self.angle.tan();
            let plane_point = self.center + self.axis * h;
            let plane_normal = self.axis;
            let denom = dot(d, plane_normal);
            if denom.abs() > 1e-9 {
                let t = dot(plane_point - r.origin(), plane_normal) / denom;
                if t > 1e-6 {
                    let p = r.at(t);
                    let v = p - self.center;
                    let h_p = dot(v, self.axis);
                    let radial = v - self.axis * h_p;
                    if radial.length() <= base_radius
                        && best.map_or(true, |(bt, _)| t < bt)
                    {
                        best = Some((t, plane_normal));
                    }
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
        let step = 1.0_f64.to_radians();
        if up && self.angle + step < std::f64::consts::FRAC_PI_2 {
            self.angle += step;
            if let Some(ref mut h) = self.height {
                *h += 1.0;
            }
        } else if !up && self.angle > step {
            self.angle -= step;
            if let Some(ref mut h) = self.height && *h > 1.0 {
                *h -= 1.0;
            }
        }
    }

    pub fn get_name(&self) -> &str {
        &self.name
    }
}
