use crate::vec3::{Vec3, dot, unit_vector, cross, rotate_around_x, rotate_around_z};
use crate::scene::{Material, Axis};
use crate::parsing::parse_file_types::{ObjectConfig, vec3_from_cfg, color_to_vec3};
use crate::ray::Ray;
use crate::hit::HitRecord;
use crate::objects_types::cube_helper::{to_local_ray, LocalHit, local_to_world};

pub struct Torus {
    pub center: Vec3,
    pub right: Vec3,
    pub up: Vec3,
    pub forward: Vec3,
    pub radius: u32,
    pub color: Vec3,
    pub material: Material,
    pub name: String,
}


impl Torus {
    pub fn new(config_object: &ObjectConfig, act_count: u32) -> Torus {
        let center: Vec3;
        let radius: u32;
        let color: Vec3 = color_to_vec3(&config_object.color);
        let material: Material;

        match &config_object.center {
            Some(center_cfg) => center = vec3_from_cfg(&center_cfg),
            None => {
                println!("Missing center for torus");
                std::process::exit(84);
            }
        }

        match &config_object.r {
            Some(r) => { if *r < 4 { radius = 4 } else { radius = *r }},
            None => {
                println!("Missing radius for torus");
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

        Torus {
            center: center,
            right: Vec3::new(1.0, 0.0, 0.0),
            up: Vec3::new(0.0, 1.0, 0.0),
            forward: Vec3::new(0.0, 0.0, 1.0),
            radius: radius,
            color: color,
            material: material,
            name: format!("Torus_{}", act_count)
        }
    }

    pub fn hit(&self, r: &Ray) -> Option<HitRecord> {
        let local = to_local_ray(r, self.center, self.right, self.up, self.forward);
        let o = local.origin;
        let d = local.dir;
        let radius = self.radius as f64;
        let radius2 = radius * radius;
        let mut r_tube = radius / 3.0 * 2.0;
        if r_tube < 2.0 { r_tube = 2.0; }

        let a = dot(d, d);
        let b = 2.0 * dot(o, d);
        let c = dot(o, o) + radius2 - r_tube*r_tube;
        let d4 = radius2 * (d.x() * d.x() + d.z() * d.z());
        let e4 = radius2 * (o.x() * o.x() + o.z() * o.z());

        let k4 = a * a;
        let k3 = 2.0 * a * b;
        let k2 = b * b + 2.0 * a * c - 4.0 * d4;
        let k1 = 2.0 * b * c - 8.0 * radius2 * (o.x() * d.x() + o.z() * d.z());
        let k0 = c * c - 4.0*e4;

        let roots = self.solve_quartic(k4, k3, k2, k1, k0);

        let t = roots.into_iter()
            .filter(|&t| t > 1e-6)
            .fold(f64::INFINITY, f64::min);
        if t == f64::INFINITY { return None; }

        let p = o + d * t;
        let q = 1.0 - radius / (p.x() * p.x() + p.z() * p.z()).sqrt();
        let local_normal = unit_vector(Vec3::new(p.x() * q, p.y(), p.z() * q));

        Some(local_to_world(
            LocalHit { t, point: p, normal: local_normal },
            r, self.right, self.up, self.forward,
            self.color, self.material.clone()
        ))
    }

    fn solve_quartic(&self, a: f64, b: f64, c: f64, d: f64, e: f64) -> Vec<f64> {
        let b = b / a;
        let c = c / a;
        let d = d / a;
        let e = e / a;
        let p = c - 3.0 * b*b / 8.0;
        let q = b*b*b / 8.0 - b * c / 2.0 + d;
        let r = -3.0 * b*b*b*b / 256.0 + b*b * c / 16.0 - b * d / 4.0 + e;

        let mut roots = Vec::new();

        if q.abs() < 1e-8 {
            let disc = p*p - 4.0 * r;
            if disc < 0.0 { return roots; }
            let sq = disc.sqrt();
            for &val in &[(-p + sq) / 2.0, (-p - sq) / 2.0] {
                if val >= 0.0 {
                    roots.push( val.sqrt() - b / 4.0);
                    roots.push(-val.sqrt() - b / 4.0);
                }
            }
            return roots;
        }

        let m = self.solve_cubic_one_real(8.0, 8.0 * p, 2.0 * p*p - 8.0 * r, -q * q);
        let sqrt_2m = (2.0 * m).abs().sqrt();
        if sqrt_2m < 1e-8 { return roots; }

        for sign in [1.0_f64, -1.0_f64] {
            let half_b = sign * sqrt_2m;
            let disc = -(3.0 * m + p + sign * q / sqrt_2m);
            if disc < 0.0 { continue; }
            let sq = disc.sqrt();
            roots.push(-b/4.0 + (half_b + sq) / 2.0);
            roots.push(-b/4.0 + (half_b - sq) / 2.0);
        }
        roots
    }

    fn solve_cubic_one_real(&self, a: f64, b: f64, c: f64, d: f64) -> f64 {
        let b = b / a;
        let c = c / a;
        let d = d / a;

        let p = c - b*b / 3.0;
        let q = 2.0 * b*b*b / 27.0 - b * c / 3.0 + d;
        let disc = q * q / 4.0 + p*p*p / 27.0;

        if disc >= 0.0 {
            let sq = disc.sqrt();
            let u = (-q/2.0 + sq).cbrt();
            let v = (-q/2.0 - sq).cbrt();
            u + v - b/3.0
        } else {
            let r = (-p*p*p/27.0).sqrt();
            let theta = (-q / (2.0*r)).clamp(-1.0, 1.0).acos();
            let m = 2.0 * r.cbrt();
            (0..3).map(|k| m * ((theta + 2.0*std::f64::consts::PI*k as f64)/3.0).cos() - b/3.0)
                .fold(f64::NEG_INFINITY, f64::max)
        }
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
        let angle = if clockwise { 3.0_f64.to_radians() } else { -3.0_f64.to_radians() };
        
        if horizontal {
            self.right = unit_vector(rotate_around_z(self.right, angle));
            self.up = unit_vector(rotate_around_z(self.up, angle));
            self.forward = unit_vector(rotate_around_z(self.forward, angle));
        } else {
            self.right = unit_vector(rotate_around_x(self.right, -angle));
            self.up = unit_vector(rotate_around_x(self.up, -angle));
            self.forward = unit_vector(rotate_around_x(self.forward, -angle));
        }

        self.forward = unit_vector(self.forward);
        self.right = unit_vector(cross(self.up, self.forward));
        self.up = unit_vector(cross(self.forward, self.right));
    }

    pub fn scale_obj(&mut self, up: bool) {
        if up {
            self.radius += 1;
        } else {
            if self.radius > 4 {
                self.radius -= 1;
            }
        }
    }

    pub fn get_name(&self) -> &str {
        &self.name
    }
}
