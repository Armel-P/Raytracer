use crate::scene::Scene;
use std::fs::OpenOptions;
use std::io::Write;

fn clamp_color_component(value: f64) -> u32 {
    value.clamp(0.0, 255.0) as u32
}

pub fn write_file(out: String, scene: &Scene) -> std::io::Result<()> {
    let mut file = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .open(out)?;

    let mut lines = format!("P3\n{} {}\n255\n", scene.screen_size.0, scene.screen_size.1);

    for color in scene.pixel_colors.iter() {
        lines.push_str(&format!(
            "{} {} {}\n",
            clamp_color_component(color.x()),
            clamp_color_component(color.y()),
            clamp_color_component(color.z())
        ));
    }
    file.write_all(lines.as_bytes())?;
    Ok(())
}
