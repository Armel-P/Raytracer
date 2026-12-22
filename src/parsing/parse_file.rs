use std::fs;
use std::path::Path;
use crate::parsing::parse_file_types::Config;
use crate::scene::Scene;


fn load_config(path: &str) -> Result<Config, Box<dyn std::error::Error>> {
    let content = fs::read_to_string(path)?;

    let config: Config = toml::from_str(&content)?;

    Ok(config)
}

pub fn parse_file(path: &str) -> Result<Scene, ()> {
    if !Path::new(path).exists() {
        print!("File not found: {}", path);
        return Err(());
    }

    let mut scenes: Vec<String> = Vec::new();

    match load_config(path) {
        Ok(mut config) => {
            scenes.push(path.to_string());
            for scene in &config.add_scenes.scenes {
                if scenes.contains(scene) {
                    print!("Scene already added: {}", scene);
                    continue;
                }
                scenes.push(scene.to_string());
                match load_config(scene) {
                    Ok(additional_config) => {
                        for object in additional_config.objects {
                            config.objects.push(object);
                        }
                        if config.lights.ambient == additional_config.lights.ambient &&
                            config.lights.diffuse == additional_config.lights.diffuse {
                            for point in additional_config.lights.points {
                                config.lights.points.push(point);
                            }
                            for directional in additional_config.lights.directional {
                                config.lights.directional.push(directional);
                            }
                        }
                    },
                    Err(_) => {
                        print!("Error parsing additional scene: {}", scene);
                        return Err(());
                    }
                }
            }
            Ok(Scene::new(config))
        }
        Err(_) => {
            print!("Error parsing file: {}\n", path);
            Err(())
        }
    }
}