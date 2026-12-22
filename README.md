# Raytracer

**Raytracer** is a CPU-based ray tracing engine written in Rust. It simulates the physical behavior of light by casting rays from a virtual
camera into a 3D scene, computing intersections with objects and shading them based on lights, materials and shadows. The engine supports both a headless discrete mode for batch rendering and an interactive graphic mode for real-time scene exploration.

---

## Project Structure

```
.
├── Cargo.lock
├── Cargo.toml
├── scene_configs/              # Config files to run the raytracer
│   ├── config_readme.toml      # Example of config test
│   └── ...
├── src/                        # All rust files
│   ├── modes/                  # Contain all loop for the differents modes
│   │   ├── mod.rs              # Link all rust files in the folder
│   │   ├── discrete.rs         # Discrete mode file
│   │   └── graphic.rs          # Graphic mode file
│   ├── objects_types/          # Contain all class for the different objects
│   │   ├── mod.rs
│   │   ├── sphere.rs           # Sphere class file
│   │   └── ...
│   ├── parsing/                # Contain all parsing files
│   │   ├── mod.rs
│   │   ├── parse_args.rs       # Arguments parsing
│   │   ├── parse_file_types.rs # Toml parsing types
│   │   └── parse_file.rs       # Toml parsing
│   ├── hit.rs                  # Hit class
│   ├── light.rs                # Light class
│   ├── main.rs                 # Main file
│   ├── objects.rs              # Polymorphic class which handle all objects
in objects_types folder
│   ├── ppm.rs                  # Create and store the scene in a ppm image
│   ├── ray.rs                  # Ray class
│   ├── scene.rs                # Principal class which render the scene
│   └── vec3.rs                 # Class to handle all vector of 3 floats (coordinates, color, ...)
```

---

## Overview

This raytracer simulates the inverse path of light to generate realistic images from a scene
description file. It supports two modes: a discrete mode that generates a PPM image directly,
and a graphic mode that opens an interactive window where you can move the camera and objects
in real time.

---

## Configuration

All hyperparameters are defined in a Toml configuration file (e.g., `config_readme.toml`):

```toml
# Camera definition
[camera]
resolution = {width = 1280, height = 720}   # Screen and ppm resolution
position = {x = 0, y = -150, z = 50}
rotation = {x = 0, y = 0, z = 0}
field_of_view = 72.0                        # In degree

# Lights definition
[lights]
ambient = 0.3
diffuse = 0.7
points = [
    {pos = {x = 200, y = -50, z = 100}, col = {r = 255, g = 100, b = 100}},
    {pos = {x = -200, y = -50, z = 100}, col = {r = 100, g = 100, b = 255}},
    {pos = {x = 0, y = 200, z = 200}, col = {r = 255, g = 255, b = 200}},
]
directional = [
    {pos = {x = 0.5, y = 1.0, z = -0.5}, col = {r = 200, g = 255, b = 200}}
]

# Objects definition
[[objects]]
object_type = "plane"
axis = "Z"                                  # X, Y or Z
position = -20
color = {r = 180, g = 180, b = 180}
texture = ""                                # If texture not empty, ignore color
material = "mirror"

[[objects]]
object_type = "sphere"
center = {x = -80, y = 20, z = 10}
r = 20
color = {r = 255, g = 80, b = 80}
texture = ""
material = "flat"

[[objects]]
object_type = "cube"
center = {x = -40, y = 30, z = 5}
height = 30
color = {r = 80, g = 200, b = 80}
texture = ""
material = "glass"

[[objects]]
object_type = "tanglecube"
center = {x = 0, y = 30, z = 10}
height = 30
color = {r = 80, g = 130, b = 255}
texture = ""
material = "flat"

[[objects]]
object_type = "torus"
center = {x = 50, y = 40, z = 15}
r = 18
color = {r = 255, g = 160, b = 30}
texture = ""
material = "flat"

[[objects]]
object_type = "triangle"
center = {x = 0, y = 70, z = 0}
v1 = {x = -100, y = 50, z = 0}
v2 = {x = 30, y = 50, z = 50}
color = {r = 220, g = 50, b = 220}
texture = ""
material = "flat"

[[objects]]
object_type = "cylinder"
center = {x = -70, y = 60, z = 30}
r = 15
color = {r = 50, g = 220, b = 220}
texture = ""
material = "flat"

[[objects]]
object_type = "limited_cylinder"
center = {x = -130, y = 50, z = 0}
height = 30
r = 12
color = {r = 255, g = 180, b = 100}
texture = ""
material = "flat"

[[objects]]
object_type = "cone"
center = {x = 90, y = 30, z = 10}
angle = 18.0
color = {r = 255, g = 230, b = 50}
texture = ""
material = "flat"

[[objects]]
object_type = "limited_cone"
center = {x = 130, y = 10, z = 60}
direction = {x = 0, y = 0, z = -1}
angle = 22.0
height = 55
color = {r = 180, g = 100, b = 255}
texture = ""
material = "flat"

[add_scenes]
scenes = []     # List of string to import other scenes
```

<img src="output/config_readme.png"/>

---

## How to Run

Use the provided shell script to train and evaluate the model:

```bash
cargo build --release
./target/release/raytracer <FLAG> <TOML FILE>
```

This will:

1. Build the binary
2. Launch raytracer (Use -h or --help without toml file to see all flags)

---

## Modes

### Discrete mode

Renders the scene described in the TOML file and saves the result as a PPM image.
No window is opened, the program exits once the image is saved.

```bash
./target/release/raytracer -d scene_configs/config_test.toml
```
or
```bash
./target/release/raytracer --discrete scene_configs/config_test.toml
```

Output: `outputs/<toml_filename>.ppm`

---

### Graphic mode

Opens an interactive window rendering the scene in real time. You can move and rotate the
camera or any object in the scene using the keyboard.

```bash
./target/release/raytracer -g scene_configs/config_test.toml
```
or
```bash
./target/release/raytracer --graphic scene_configs/config_test.toml
```
Output: `<TOML filename>/screenshot_<COUNT>.ppm`

#### Controls

Two modes are available: **Camera mode** (default on startup) and **Object mode**.
The current mode and selected object are printed in the terminal on each switch.

| Key | Camera mode | Object mode |
|-----|-------------|-------------|
| `X` | Move camera on X axis (forward) | Move object on X axis (forward) |
| `Shift + X` | Move camera on X axis (backward) | Move object on X axis (backward) |
| `Y` | Move camera on Y axis (forward) | Move object on Y axis (forward) |
| `Shift + Y` | Move camera on Y axis (backward) | Move object on Y axis (backward) |
| `Z` | Move camera on Z axis (forward) | Move object on Z axis (forward) |
| `Shift + Z` | Move camera on Z axis (backward) | Move object on Z axis (backward) |
| `↑ ↓` | Pitch (rotate up/down) | Pitch object |
| `← →` | Yaw (rotate left/right) | Yaw object |
| `O` | Switch to object mode (first object) | Cycle to next object |
| `C` | | Switch back to camera mode |
| `U` | | Scale object up |
| `D` | | Scale object down |
| `S` | Save screenshot to output | Save screenshot to output |
| `Escape` | Exit | Exit |

---

## Scene imports

The `add_scenes` field allows importing other TOML scene files into the current one:

```toml
[add_scenes]
scenes = ["other_scene.toml", "lights_setup.toml"]
```

Imported objects and lights are merged into the current scene. The parser tracks filenames
already loaded and skips any duplicate, so circular imports (A imports B which imports A)
are safe and will not cause infinite loading.

---

## Features

### Primitives

All primitives support flat color and texture mapping, and can be freely placed, rotated and scaled in the scene.

| Primitive | Description |
|-----------|-------------|
| Sphere | Perfect sphere defined by a center and radius |
| Plane | Infinite plane aligned on X, Y or Z axis |
| Cylinder | Infinite cylinder along an axis |
| Limited cylinder | Cylinder with a defined height |
| Cone | Infinite cone defined by an angle |
| Limited cone | Cone with a height limit |
| Cube | Axis-aligned box with rotation support |
| Tanglecube | Cube with cylindrical tunnels drilled through each face |
| Torus | Donut shape defined by a large and small radius, solved analytically |
| Triangle | Single triangle defined by 3 vertices |

---

### Lights

The engine supports multiple light sources in a single scene, each with its own color and
intensity. Shadows are computed by casting shadow rays from each hit point toward every light
source — if an object is in the way, the point is in shadow.

| Feature | Description |
|---------|-------------|
| Ambient light | Global constant illumination, avoids fully black areas |
| Point lights | Omnidirectional light from a position, with RGB color |
| Directional lights | Infinite distance light with a fixed direction, like the sun |
| Colored lights | Each light source has its own RGB color, tinting the scene |
| Drop shadows | Hard shadows cast by all opaque objects |
| Gradient/Soft shadows | Shadow intensity varies by the edge |

---

### Materials

Materials define how a surface interacts with light beyond simple color.

| Material | Description |
|----------|-------------|
| `flat` | Diffuse shading with ambient and directional components |
| `mirror` | Perfect specular reflection — the surface reflects the scene |
| `glass` | Transparency with refraction — bends light according to Snell's law |

---

### Transformations

All objects (except planes) support the following transformations, both from the config file
and interactively in graphic mode:

- **Translation** on X, Y and Z axes
- **Rotation** around X (pitch) and Z (yaw) axes
- **Scale** — uniform scaling of the object size

---

### Scene imports

Scenes can import other TOML scene files, merging their objects and lights into the current
scene. The parser tracks every filename already loaded and skips duplicates, so circular
imports (A imports B which imports A) are detected and safe — no infinite loading.

```toml
[add_scenes]
scenes = ["lights_setup.toml", "objects/sphere_cluster.toml"]
```
