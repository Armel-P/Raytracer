use crate::vec3::Vec3;
use crate::scene::Material;

pub struct HitRecord {
    pub t: f64,
    pub point: Vec3,
    pub normal: Vec3,
    pub color: Vec3,
    pub material: Material,
}