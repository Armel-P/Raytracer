use crate::objects_types::{sphere::Sphere, plane::Plane,
    cylinder::Cylinder, cone::Cone, cube::Cube, tanglecube::Tanglecube,
    torus::Torus, triangle::Triangle};
use crate::ray::Ray;
use crate::parsing::parse_file_types::ObjectConfig;
use crate::hit::HitRecord;
use crate::scene::Axis;

use std::process::exit;

pub trait ObjectDefinitions {
    fn hit(&self, r: &Ray) -> Option<HitRecord>;
    fn move_obj(&mut self, axis: Axis, forward: bool);
    fn rotate_obj(&mut self, horizontal: bool, clockwise: bool);
    fn scale_obj(&mut self, up: bool);
    fn get_name(&self) -> String;
}

impl ObjectDefinitions for Sphere {
    fn hit(&self, r: &Ray) -> Option<HitRecord> {
        self.hit(r)
    }

    fn move_obj(&mut self, axis: Axis, forward: bool) {
        self.move_obj(axis, forward)
    }

    fn rotate_obj(&mut self, horizontal: bool, clockwise: bool) {
        self.rotate_obj(horizontal, clockwise)
    }

    fn scale_obj(&mut self, up: bool) {
        self.scale_obj(up);
    }

    fn get_name(&self) -> String {
        self.get_name().to_string()
    }
}

impl ObjectDefinitions for Plane {
    fn hit(&self, r: &Ray) -> Option<HitRecord> {
        self.hit(r)
    }

    fn move_obj(&mut self, axis: Axis, forward: bool) {
        self.move_obj(axis, forward)
    }

    fn rotate_obj(&mut self, horizontal: bool, clockwise: bool) {
        self.rotate_obj(horizontal, clockwise)
    }

    fn scale_obj(&mut self, up: bool) {
        self.scale_obj(up);
    }

    fn get_name(&self) -> String {
        self.get_name().to_string()
    }
}

impl ObjectDefinitions for Cylinder {
    fn hit(&self, r: &Ray) -> Option<HitRecord> {
        self.hit(r)
    }

    fn move_obj(&mut self, axis: Axis, forward: bool) {
        self.move_obj(axis, forward)
    }

    fn rotate_obj(&mut self, horizontal: bool, clockwise: bool) {
        self.rotate_obj(horizontal, clockwise)
    }

    fn scale_obj(&mut self, up: bool) {
        self.scale_obj(up);
    }

    fn get_name(&self) -> String {
        self.get_name().to_string()
    }
}

impl ObjectDefinitions for Cone {
    fn hit(&self, r: &Ray) -> Option<HitRecord> {
        self.hit(r)
    }

    fn move_obj(&mut self, axis: Axis, forward: bool) {
        self.move_obj(axis, forward)
    }

    fn rotate_obj(&mut self, horizontal: bool, clockwise: bool) {
        self.rotate_obj(horizontal, clockwise)
    }

    fn scale_obj(&mut self, up: bool) {
        self.scale_obj(up);
    }

    fn get_name(&self) -> String {
        self.get_name().to_string()
    }
}

impl ObjectDefinitions for Cube {
    fn hit(&self, r: &Ray) -> Option<HitRecord> {
        self.hit(r)
    }

    fn move_obj(&mut self, axis: Axis, forward: bool) {
        self.move_obj(axis, forward)
    }

    fn rotate_obj(&mut self, horizontal: bool, clockwise: bool) {
        self.rotate_obj(horizontal, clockwise)
    }

    fn scale_obj(&mut self, up: bool) {
        self.scale_obj(up);
    }

    fn get_name(&self) -> String {
        self.get_name().to_string()
    }
}

impl ObjectDefinitions for Tanglecube {
    fn hit(&self, r: &Ray) -> Option<HitRecord> {
        self.hit(r)
    }

    fn move_obj(&mut self, axis: Axis, forward: bool) {
        self.move_obj(axis, forward)
    }

    fn rotate_obj(&mut self, horizontal: bool, clockwise: bool) {
        self.rotate_obj(horizontal, clockwise)
    }

    fn scale_obj(&mut self, up: bool) {
        self.scale_obj(up);
    }

    fn get_name(&self) -> String {
        self.get_name().to_string()
    }
}

impl ObjectDefinitions for Torus {
    fn hit(&self, r: &Ray) -> Option<HitRecord> {
        self.hit(r)
    }

    fn move_obj(&mut self, axis: Axis, forward: bool) {
        self.move_obj(axis, forward)
    }

    fn rotate_obj(&mut self, horizontal: bool, clockwise: bool) {
        self.rotate_obj(horizontal, clockwise)
    }

    fn scale_obj(&mut self, up: bool) {
        self.scale_obj(up);
    }

    fn get_name(&self) -> String {
        self.get_name().to_string()
    }
}

impl ObjectDefinitions for Triangle {
    fn hit(&self, r: &Ray) -> Option<HitRecord> {
        self.hit(r)
    }

    fn move_obj(&mut self, axis: Axis, forward: bool) {
        self.move_obj(axis, forward)
    }

    fn rotate_obj(&mut self, horizontal: bool, clockwise: bool) {
        self.rotate_obj(horizontal, clockwise)
    }

    fn scale_obj(&mut self, up: bool) {
        self.scale_obj(up);
    }

    fn get_name(&self) -> String {
        self.get_name().to_string()
    }
}

impl dyn ObjectDefinitions {
    pub fn new(config_object: &ObjectConfig, act_count: u32) -> Box<dyn ObjectDefinitions> {
        match config_object.object_type.as_str() {
            "sphere" => Box::new(Sphere::new(config_object, act_count)),
            "plane" => Box::new(Plane::new(config_object, act_count)),
            "cylinder" | "limited_cylinder" => Box::new(Cylinder::new(config_object, act_count)),
            "cone" | "limited_cone" => Box::new(Cone::new(config_object, act_count)),
            "cube" => Box::new(Cube::new(config_object, act_count)),
            "tanglecube" => Box::new(Tanglecube::new(config_object, act_count)),
            "torus" => Box::new(Torus::new(config_object, act_count)),
            "triangle" => Box::new(Triangle::new(config_object, act_count)),
            _ => {
                println!("Unknown object: {}", config_object.object_type);
                exit(84);
            }
        }
    }
}

pub type Object = Box<dyn ObjectDefinitions>;
