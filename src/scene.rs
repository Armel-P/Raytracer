use crate::vec3::{cross, unit_vector, Vec3};
use crate::objects::{Object, ObjectDefinitions};
use crate::parsing::parse_file_types::{Config, CameraConfig, ObjectCount, vec3_from_cfg};
use crate::light::Light;

use strum_macros::EnumIter;

#[derive(Clone)]
pub enum Material {
    Flat,
    Glass { ior: f64 },
    Mirror { reflectivity: f64 },
}

#[derive(Debug, EnumIter)]
pub enum Axis {
    X,
    Y,
    Z,
}

pub struct Camera {
    position: Vec3,
    rotation: Vec3,
    field_of_view: f64,
}

impl Camera {
    fn new(cam_config: CameraConfig) -> Camera {
        Camera {
            position: vec3_from_cfg(&cam_config.position),
            rotation: vec3_from_cfg(&cam_config.rotation),  // Y-up convention
            field_of_view: cam_config.field_of_view,
        }
    }

    pub fn move_cam(&mut self, axis: Axis, forward: bool) {
        let modifier = if forward {3.0} else {-3.0};
    
        match axis {
            Axis::X => self.position.modif_x(modifier),
            Axis::Y => self.position.modif_y(modifier),
            Axis::Z => self.position.modif_z(modifier),
        }
    }

    pub fn rotate_cam(&mut self, horizontal: bool, clockwise: bool) {
        let modifier = if clockwise { 3.0_f64.to_radians() } else { -3.0_f64.to_radians() };

        if horizontal {
            self.rotation.modif_z(modifier);
        } else { // up case
            self.rotation.modif_x(modifier);
        }
    }

    pub fn forward(&self) -> Vec3 {
        let pitch = self.rotation.x();
        let yaw = self.rotation.z();

        let x = yaw.sin() * pitch.cos();
        let y = yaw.cos() * pitch.cos();
        let z = pitch.sin();

        unit_vector(Vec3::new(x, y, z))
    }

    pub fn up(&self) -> Vec3 {
        let forward = self.forward();
        let world_up = Vec3::new(0.0, 0.0, 1.0);

        let right = unit_vector(cross(forward, world_up));
        unit_vector(cross(right, forward))
    }
}

pub struct Scene {
    pub screen_size: (u32, u32),
    pub camera: Camera,
    pub lights: Light,
    pub objects: Vec<Object>,
    pub pixel_colors: Vec<Vec3>,
}

impl Scene {
    pub fn new(config: Config) -> Scene {
        let screen_size: (u32, u32) = (config.camera.resolution.width, config.camera.resolution.height);
        let camera: Camera = Camera::new(config.camera);
        let lights: Light = Light::new(&config.lights);

        let mut counts: ObjectCount = ObjectCount {sphere: 0, plane: 0, cylinder: 0, cone: 0, triangle: 0};
        let objects: Vec<Object> = config.objects.iter().map(|def| {
            <dyn ObjectDefinitions>::new(def, counts.next(def.object_type.as_str()))
        }).collect();

        let pixel_colors = vec![Vec3::new(0 as f64, 0 as f64, 0 as f64); screen_size.0 as usize * screen_size.1 as usize];

        Scene { screen_size, camera, lights, objects, pixel_colors }
    }

    pub fn render(&mut self) {
        let (width, height) = self.screen_size;
        let aspect_ratio = width as f64 / height as f64;
        let theta = self.camera.field_of_view.to_radians();
        let viewport_height = 2.0 * (theta / 2.0).tan();
        let viewport_width = aspect_ratio * viewport_height;

        let origin = self.camera.position;
        let forward = self.camera.forward();
        let up = self.camera.up();
        let right = unit_vector(cross(forward, up));
        let horizontal = right * viewport_width;
        let vertical = up * viewport_height;
        let lower_left_corner = origin + forward - horizontal * 0.5 - vertical * 0.5;

        for y in 0..height {
            for x in 0..width {
                let u = x as f64 / (width - 1) as f64;
                let v = 1.0 - y as f64 / (height - 1) as f64;
                let direction = unit_vector(
                    lower_left_corner + horizontal * u + vertical * v - origin,
                );
                let ray = crate::ray::Ray::new(origin, direction);
                let color = ray.ray_color(&self.objects, &self.lights) * 255.0;
                let index = (y * width + x) as usize;
                self.pixel_colors[index] = color;
            }
        }
    }
}
