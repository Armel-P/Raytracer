use crate::vec3::{unit_vector, Vec3, dot, cross};
use crate::objects::Object;
use crate::light::Light;
use crate::scene::Material;
use crate::hit::HitRecord;

const SHADOW_SAMPLES: [(f64, f64, f64); 8] = [
    ( 0.484,  0.875,  0.000),
    (-0.576,  0.625,  0.528),
    ( 0.081,  0.375, -0.924),
    ( 0.604,  0.125,  0.786),
    (-0.977, -0.125, -0.170),
    ( 0.778, -0.375, -0.502),
    (-0.203, -0.625,  0.754),
    (-0.359, -0.875,  0.325),
];

const POINT_LIGHT_RADIUS: f64 = 8.0;
const DIRECTIONAL_CONE_RADIUS: f64 = 0.04;

pub struct Ray {
    pub origin: Vec3,
    pub direction: Vec3,
}

impl Ray {
    pub fn new(origin: Vec3, direction: Vec3) -> Ray {
        Ray { origin, direction }
    }

    pub fn at(&self, t: f64) -> Vec3 {
        self.origin + self.direction * t
    }

    pub fn origin(&self) -> Vec3 {
        self.origin
    }

    pub fn direction(&self) -> Vec3 {
        self.direction
    }

    pub fn ray_color(&self, objects: &[Object], light: &Light) -> Vec3 {
        self.ray_color_recursive(objects, light, 0, false)
    }

    fn ray_color_recursive(&self, objects: &[Object], light: &Light, depth: u32, inside_glass: bool) -> Vec3 {
        const MAX_DEPTH: u32 = 5;

        if depth >= MAX_DEPTH {
            return Vec3::new(0.0, 0.0, 0.0);
        }
        let mut hits: Vec<HitRecord> = objects
            .iter()
            .filter_map(|obj| obj.hit(self))
            .collect();

        hits.sort_by(|a, b| a.t.partial_cmp(&b.t).unwrap());

        let Some(hit) = hits.into_iter().next() else {
            return Vec3::new(0.0, 0.0, 0.0);
        };

        match hit.material {
            Material::Flat => {
                let shadow_origin = hit.point + hit.normal * 1e-4;
                let mut lighting = hit.color * light.ambient;
                for light_pt in &light.light_points {
                    let visibility = point_light_visibility(shadow_origin, light_pt.pos, objects);
                    if visibility <= 0.0 {
                        continue;
                    }
                    let light_dir = unit_vector(light_pt.pos - hit.point);
                    let factor = f64::max(0.0, dot(hit.normal, light_dir)) * light.diffuse * visibility;
                    lighting += hit.color * light_pt.col * factor;
                }
                for directional in &light.directional_lights {
                    let light_dir = unit_vector(-directional.pos);
                    let visibility = directional_visibility(shadow_origin, light_dir, objects);
                    if visibility <= 0.0 {
                        continue;
                    }
                    let factor = f64::max(0.0, dot(hit.normal, light_dir)) * light.diffuse * visibility;
                    lighting += hit.color * directional.col * factor;
                }
                lighting
            }
            Material::Mirror { reflectivity } => {
                let reflect_dir = reflect(self.direction, hit.normal);
                let reflect_origin = hit.point + hit.normal * 1e-4;
                let reflect_ray = Ray::new(reflect_origin, reflect_dir);
                let reflected = reflect_ray.ray_color_recursive(objects, light, depth + 1, inside_glass);
                reflected * reflectivity
            }
            Material::Glass { ior } => {
                if inside_glass {
                    let exiting_dir = refract(self.direction, -hit.normal, ior);
                    let exit_origin = hit.point + hit.normal * 1e-4;
                    let exit_ray = Ray::new(exit_origin, exiting_dir);
                    let exit_color = exit_ray.ray_color_recursive(objects, light, depth + 1, false);
                    exit_color
                } else {
                    let refracted_dir = refract(self.direction, hit.normal, ior);
                    let pass_origin = hit.point - hit.normal * 1e-4;
                    let pass_ray = Ray::new(pass_origin, refracted_dir);
                    let pass_color = pass_ray.ray_color_recursive(objects, light, depth + 1, true);
                    pass_color
                }
            }
        }
    }
}

fn point_light_visibility(origin: Vec3, light_pos: Vec3, objects: &[Object]) -> f64 {
    let mut unblocked = 0;
    for &(ox, oy, oz) in SHADOW_SAMPLES.iter() {
        let target = light_pos + Vec3::new(ox, oy, oz) * POINT_LIGHT_RADIUS;
        let to_light = target - origin;
        let distance = to_light.length();
        let shadow_ray = Ray::new(origin, to_light / distance);
        let blocked = objects
            .iter()
            .filter_map(|obj| obj.hit(&shadow_ray))
            .any(|hit| hit.t > 1e-4 && hit.t < distance);
        if !blocked {
            unblocked += 1;
        }
    }
    unblocked as f64 / SHADOW_SAMPLES.len() as f64
}

fn directional_visibility(origin: Vec3, light_dir: Vec3, objects: &[Object]) -> f64 {
    let helper = if light_dir.x().abs() > 0.9 {
        Vec3::new(0.0, 1.0, 0.0)
    } else {
        Vec3::new(1.0, 0.0, 0.0)
    };
    let u = unit_vector(cross(light_dir, helper));
    let v = cross(light_dir, u);

    let mut unblocked: i32 = 0;
    for &(ox, _, oz) in SHADOW_SAMPLES.iter() {
        let dir = unit_vector(
            light_dir + u * (ox * DIRECTIONAL_CONE_RADIUS) + v * (oz * DIRECTIONAL_CONE_RADIUS),
        );
        let shadow_ray = Ray::new(origin, dir);
        let blocked = objects
            .iter()
            .filter_map(|obj| obj.hit(&shadow_ray))
            .any(|hit| hit.t > 1e-4);
        if !blocked {
            unblocked += 1;
        }
    }
    unblocked as f64 / SHADOW_SAMPLES.len() as f64
}

fn reflect(direction: Vec3, normal: Vec3) -> Vec3 {
    direction - normal * 2.0 * dot(direction, normal)
}

fn refract(direction: Vec3, normal: Vec3, ior: f64) -> Vec3 {
    let d = unit_vector(direction);
    let n = unit_vector(normal);

    let cos_i = -dot(d, n);
    let n_ratio = if cos_i > 0.0 { 1.0 / ior } else { ior };
    let cos_i = cos_i.abs();

    let sin_t2 = n_ratio * n_ratio * (1.0 - cos_i * cos_i);

    if sin_t2 > 1.0 {
        return reflect(d, n);
    }

    let cos_t = (1.0 - sin_t2).sqrt();
    let normal_sign = if dot(d, n) > 0.0 { -1.0 } else { 1.0 };

    unit_vector(d * n_ratio + n * (n_ratio * cos_i - cos_t) * normal_sign)
}