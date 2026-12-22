use crate::vec3::{Vec3, unit_vector, cross, rotate_around_x, rotate_around_z};
use crate::scene::{Material, Axis};
use crate::parsing::parse_file_types::{ObjectConfig, vec3_from_cfg, color_to_vec3};
use crate::ray::Ray;
use crate::hit::HitRecord;
use crate::objects_types::cube_helper::{hit_cube, LocalHit, to_local_ray, local_to_world};

use strum::IntoEnumIterator;

pub struct Tanglecube {
    pub center: Vec3,
    pub right: Vec3,
    pub up: Vec3,
    pub forward: Vec3,
    pub edge: f64,
    pub color: Vec3,
    pub material: Material,
    pub name: String,
}

impl Tanglecube {
    pub fn new(config_object: &ObjectConfig, act_count: u32) -> Tanglecube {
        let center: Vec3;
        let edge: f64;
        let color: Vec3 = color_to_vec3(&config_object.color);
        let material: Material;

        match &config_object.center {
            Some(center_cfg) => center = vec3_from_cfg(&center_cfg),
            None => {
                println!("Missing center for Tanglecube");
                std::process::exit(84);
            }
        }

        match &config_object.height {
            Some(h) => edge = *h,
            None => {
                println!("Missing height for Tanglecube");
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

        Tanglecube {
            center: center,
            right: Vec3::new(1.0, 0.0, 0.0),
            up: Vec3::new(0.0, 1.0, 0.0),
            forward: Vec3::new(0.0, 0.0, 1.0),
            edge: edge,
            color: color,
            material: material,
            name: format!("Tanglecube_{}", act_count)
        }
    }

    pub fn hit(&self, r: &Ray) -> Option<HitRecord> {
        let half = self.edge / 2.0;
        let radius = self.edge / 2.5;
        let local = to_local_ray(r, self.center, self.right, self.up, self.forward);
        let min = Vec3::new(-half, -half, -half);
        let max = Vec3::new( half,  half,  half);

        let mut candidates: Vec<LocalHit> = Vec::new();

        if let Some(hit) = hit_cube(local.origin, local.dir, min, max, radius) {
            candidates.push(hit);
        }
        for axis in Axis::iter() {
            if let Some(hit) = self.hit_cylinder(local.origin, local.dir, radius, half, axis) {
                candidates.push(hit);
            }
        }

        let best = candidates.into_iter()
            .filter(|h| h.t > 1e-6)
            .min_by(|a, b| a.t.partial_cmp(&b.t).unwrap())?;

        Some(local_to_world(best, r, self.right, self.up, self.forward, self.color, self.material.clone()))
    }

    fn hit_cylinder(&self, origin: Vec3, dir: Vec3, radius: f64, half: f64, axis: Axis) -> Option<LocalHit> {
        let (a0, a1, a2) = match axis {
            Axis::X => (0, 1, 2),
            Axis::Y => (1, 0, 2),
            Axis::Z => (2, 0, 1),
        };

        let o = [origin.x(), origin.y(), origin.z()];
        let d = [dir.x(), dir.y(), dir.z()];

        let a = d[a1] * d[a1] + d[a2] * d[a2];
        if a.abs() < 1e-8 { return None; }

        let b = 2.0 * (o[a1] * d[a1] + o[a2] * d[a2]);
        let c = o[a1] * o[a1] + o[a2] * o[a2] - radius * radius;

        let disc = b * b - 4.0 * a * c;
        if disc < 0.0 { return None; }

        let sqrt_disc = disc.sqrt();
        let ts = [(-b - sqrt_disc) / (2.0 * a), (-b + sqrt_disc) / (2.0 * a)];
        let mut best_hit: Option<LocalHit> = None;

        for t in ts {
            if t < 1e-6 { continue; }

            let p = origin + dir * t;
            let p_arr = [p.x(), p.y(), p.z()];

            if p_arr[a0] < -half || p_arr[a0] > half { continue; }

            let in_cyl1 = p_arr[a0] * p_arr[a0] + p_arr[a2] * p_arr[a2] < radius * radius;
            let in_cyl2 = p_arr[a0] * p_arr[a0] + p_arr[a1] * p_arr[a1] < radius * radius;
            if in_cyl1 || in_cyl2 { continue; }

            let mut n = [0.0_f64; 3];
            n[a1] = p_arr[a1];
            n[a2] = p_arr[a2];
            let normal = unit_vector(Vec3::new(n[0], n[1], n[2]));

            match &best_hit {
                Some(hit) if hit.t < t => {}
                _ => best_hit = Some(LocalHit { t, point: p, normal })
            }
        }
        best_hit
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
            self.edge += 1.0;
        } else {
            if self.edge > 1.0 {
                self.edge -= 1.0;
            }
        }
    }

    pub fn get_name(&self) -> &str {
        &self.name
    }
}
