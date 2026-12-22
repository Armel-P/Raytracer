use std::env;

pub enum Mode {
    Help,
    Discrete,
    Graphic,
    Error,
}

pub struct Args {
    pub mode: Mode,
    pub config_path: String,
}

fn print_help() {
    println!("USAGE");
    println!("  raytracer [-d|--discrete] <config.toml>");
    println!("  raytracer [-g|--graphic] <config.toml>\n");
    println!("OPTIONS");
    println!("  -d, --discrete    Use discrete ray marching");
    println!("  -g, --graphic     Use graphic ray marching");
    println!("  <config.toml>     Path to the scene configuration file");
}

pub fn parse_args() -> Args {
    let args: Vec<String> = env::args().collect();
    let mut args_parse: Args = Args { mode: Mode::Error, config_path: String::new() };

    if args.len() == 2 && (args[1] == "-h" || args[1] == "--help") {
        print_help();
        args_parse.mode = Mode::Help;
        return args_parse;
    }

    if args.len() != 3 {
        println!("Try using -h or --help for usage information.");
        return args_parse;
    }

    for arg in &args[1..] {
        match arg.as_str() {
            "-d" | "--discrete" => args_parse.mode = Mode::Discrete,
            "-g" | "--graphic" => args_parse.mode = Mode::Graphic,
            _ => args_parse.config_path = arg.clone(),
        }
    }

    args_parse
}