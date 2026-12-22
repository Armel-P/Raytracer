mod ppm;
mod vec3;
mod light;
mod ray;
mod parsing;
mod hit;
mod objects;
mod objects_types;
mod scene;
mod modes;

use std::process::exit;
use parsing::parse_args::{Mode, Args, parse_args};
use modes::{discrete::discrete_mode, graphic::graphic_mode};

fn main() {
    let args: Args = parse_args();

    match args.mode {
        Mode::Help => exit(0),
        Mode::Discrete => exit(discrete_mode(args.config_path)),
        Mode::Graphic => exit(graphic_mode(args.config_path)),
        Mode::Error => exit(84),
    }
}
