use crate::vec3::{Vec3, dot, unit_vector};
use crate::hit::{HitRecord};
use crate::scene::{Material};
use crate::ray::{Ray};

pub struct LocalHit {
    pub t: f64,
    pub point: Vec3,
    pub normal: Vec3,
}

pub struct LocalRay {
    pub origin: Vec3,
    pub dir: Vec3,
}

pub fn to_local_ray(r: &Ray, center: Vec3, right: Vec3, up: Vec3, forward: Vec3) -> LocalRay {
    let rel = r.origin() - center;
    LocalRay {
        origin: Vec3::new(dot(rel, right), dot(rel, up), dot(rel, forward)),
        dir: Vec3::new(dot(r.direction(), right), dot(r.direction(), up), dot(r.direction(), forward)),
    }
}

pub fn hit_cube(origin: Vec3, dir: Vec3, min: Vec3, max: Vec3, hole_radius: f64) -> Option<LocalHit> {
    let (txmin, txmax) = slab(origin.x(), dir.x(), min.x(), max.x())?;
    let (tymin, tymax) = slab(origin.y(), dir.y(), min.y(), max.y())?;
    let (tzmin, tzmax) = slab(origin.z(), dir.z(), min.z(), max.z())?;

    let t_enter = txmin.max(tymin).max(tzmin);
    let t_exit  = txmax.min(tymax).min(tzmax);
    if t_enter > t_exit { return None; }

    for t in [t_enter, t_exit] {
        if t < 1e-6 { continue; }

        let p = origin + dir * t;
        let r2 = hole_radius * hole_radius;

        let in_x_tunnel = p.y()*p.y() + p.z()*p.z() < r2;
        let in_y_tunnel = p.x()*p.x() + p.z()*p.z() < r2;
        let in_z_tunnel = p.x()*p.x() + p.y()*p.y() < r2;
        if in_x_tunnel || in_y_tunnel || in_z_tunnel { continue; }

        let normal = cube_normal(p, min, max);
        return Some(LocalHit {t: t, 
                              point: p,
                              normal: normal });
    }
    None
}

pub fn local_to_world(hit: LocalHit, r: &Ray, right: Vec3, up: Vec3, forward: Vec3,
    color: Vec3, material: Material) -> HitRecord {
    let world_normal = right * hit.normal.x()
                     + up * hit.normal.y()
                     + forward * hit.normal.z();
    HitRecord {
        t: hit.t,
        point: r.at(hit.t),
        normal: unit_vector(world_normal),
        color,
        material,
    }
}

fn slab(origin: f64, dir: f64, min: f64, max: f64) -> Option<(f64, f64)> {
    if dir.abs() < 1e-8 {
        if origin < min || origin > max { return None; }
        return Some((f64::NEG_INFINITY, f64::INFINITY));
    }
    let t0 = (min - origin) / dir;
    let t1 = (max - origin) / dir;
    Some(if t0 < t1 { (t0, t1) } else { (t1, t0) })
}

fn cube_normal(p: Vec3, min: Vec3, max: Vec3) -> Vec3 {
    let epsilon = 1e-4;
    if (p.x() - max.x()).abs() < epsilon { return Vec3::new( 1.0, 0.0, 0.0); }
    if (p.x() - min.x()).abs() < epsilon { return Vec3::new(-1.0, 0.0, 0.0); }
    if (p.y() - max.y()).abs() < epsilon { return Vec3::new( 0.0, 1.0, 0.0); }
    if (p.y() - min.y()).abs() < epsilon { return Vec3::new( 0.0,-1.0, 0.0); }
    if (p.z() - max.z()).abs() < epsilon { return Vec3::new( 0.0, 0.0, 1.0); }
    Vec3::new(0.0, 0.0, -1.0)
}
