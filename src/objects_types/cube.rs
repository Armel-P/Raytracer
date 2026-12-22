use crate::vec3::{Vec3, unit_vector, cross, rotate_around_x, rotate_around_z};
use crate::scene::{Material, Axis};
use crate::parsing::parse_file_types::{ObjectConfig, vec3_from_cfg, color_to_vec3};
use crate::ray::Ray;
use crate::hit::HitRecord;
use crate::objects_types::cube_helper::{hit_cube, to_local_ray, local_to_world};

pub struct Cube {
    pub center: Vec3,
    pub right: Vec3,
    pub up: Vec3,
    pub forward: Vec3,
    pub edge: f64,
    pub color: Vec3,
    pub material: Material,
    pub name: String,
}

impl Cube {
    pub fn new(config_object: &ObjectConfig, act_count: u32) -> Cube {
        let center: Vec3;
        let edge: f64;
        let color: Vec3 = color_to_vec3(&config_object.color);
        let material: Material;

        match &config_object.center {
            Some(center_cfg) => center = vec3_from_cfg(&center_cfg),
            None => {
                println!("Missing center for cube");
                std::process::exit(84);
            }
        }

        match &config_object.height {
            Some(h) => edge = *h,
            None => {
                println!("Missing height for cube");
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

        Cube {
            center: center,
            right: Vec3::new(1.0, 0.0, 0.0),
            up: Vec3::new(0.0, 1.0, 0.0),
            forward: Vec3::new(0.0, 0.0, 1.0),
            edge: edge,
            color: color,
            material: material,
            name: format!("Cube_{}", act_count)
        }
    }

    pub fn hit(&self, r: &Ray) -> Option<HitRecord> {
        let half = self.edge / 2.0;
        let local = to_local_ray(r, self.center, self.right, self.up, self.forward);
        let min = Vec3::new(-half, -half, -half);
        let max = Vec3::new( half,  half,  half);

        let hit = hit_cube(local.origin, local.dir, min, max, 0.0)?;
        Some(local_to_world(hit, r, self.right, self.up, self.forward, self.color, self.material.clone()))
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
