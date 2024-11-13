<h1 align="center">RT 🖼️</h1>

<div align="center">
  <img alt="Rust" src="https://img.shields.io/badge/Rust-brown?logo=rust&logoColor=white&style=flat&labelColor=2c3e50">
  <img alt="Repository size" src="https://img.shields.io/badge/Repository size-3.3M-green">
  <img alt="License" src="https://img.shields.io/badge/License-ZONE01-blue">
</div>

<div align="center">
  <a href="#description-🎨">🎨 Description</a> • 
  <a href="#objectives-🎯">🎯 Objectives</a> • 
  <a href="#features-🛠️">🛠️ Features</a> • 
  <a href="#how-to-run-🧭">🧭 How to run</a> • 
  <a href="#file-structure-🖥️">🖥️ File structure </a> • 
  <a href="#illustrations-🖼️">🖼️ Illustrations</a> • 
  <a href="#contributors-👥">👥 Contributors</a>
</div>

---

## Description 🎨

In this project, we will build a basic **ray tracer** that renders 3D scenes into 2D images using the ray tracing technique. Ray tracing simulates light rays as they interact with objects, capturing effects like shadows, reflections, and refractions, which will allow us to create realistic images.

Our ray tracer will be able to handle various geometric shapes, including spheres, cubes, flat planes, and cylinders. We will control object placement and adjust the camera’s position and angle to view the scene from different perspectives. Additionally, we’ll implement basic light management, including brightness and shadows, to enhance realism in our scenes.

The project will produce output images in .ppm format, a simple image format, allowing us to directly control the color values for each pixel. This approach will provide us with a clear understanding of how each element in the scene is calculated and rendered. Through this project, we aim to explore core principles in ray tracing, CGI, and the underlying mathematics of geometric transformations and light simulation.

## Objectives 🎯

In this project, we aim to create a basic ray tracer capable of rendering simple 3D scenes with realistic lighting and shading. Our ray tracer will generate images in .ppm format, displaying various objects and their interactions with light sources.

Our ray tracer will:

- **Rendering geometric shapes**: a sphere, a cube, a flat plane, and a cylinder.
- **Object positioning control**: Allow us to modify the position of each object, enabling flexible scene composition (e.g., moving a sphere to coordinates (1,1,1)).
- **Camera perspective**: Provide the ability to view the same scene from different perspectives by adjusting the camera position and angle.
- **Light management**: Include basic lighting effects, such as brightness adjustments and shadow casting, to simulate realistic light interaction.

To demonstrate these capabilities, we will generate four images with the following scenarios:

- A scene with a single sphere.
- A scene containing a cube on a flat plane, rendered with reduced brightness.
- A scene with one of each object (sphere, cube, cylinder, and flat plane).
- The same scene as above but viewed from a different camera angle.

All images will have a resolution of **800x600 pixels** pixels. However, for testing, we recommend using lower resolutions to reduce rendering time.

---

## Features 🛠️

### 1. Create 3D objects 🌐

Our ray tracer supports several types of 3D objects, including spheres, cubes, cylinders and planes.

#### 🟠 How to Create a Sphere 🌐

In this section, we will guide you step-by-step to create a sphere in our ray tracer! This is a fundamental step in setting up your 3D scene and will help you get started with visualizing your objects in space. 🌍

##### 🔹 Step-by-Step Guide 📋

- Import necessary modules 📥

  First, we need to import the required modules and dependencies to get everything up and running.

```rust
use crate::{models::color::Color, models::vector::{Point3, Vec3}};
use crate::renderer::material::Lambertian;
use std::rc::Rc;
```

- Define the sphere's material 🎨

  Create a material for your sphere using the Lambertian model. In this example, we will use a beautiful red color 🌹 with RGB values (0.8, 0.1, 0.1).

```rust
let sphere_material = Rc::new(Lambertian::new(Color::new(0.8, 0.1, 0.1)));
```

- Create the sphere ⚽

  Now, we define the sphere’s position and radius, and assign the material we just created to it. The sphere will appear at the origin (0.0, 0.0, 0.0) with a radius of 0.5.

```rust
let sphere = Sphere::new(Point3::new(0.0, 0.0, 0.0), 0.5, sphere_material);
```

- <span style="color: yellow;"> Explanation 🔍
  Here’s a breakdown of the code:

> `Point3::new(x, y, z)` : Defines the position of the sphere in 3D space. The (x, y, z) values specify where the sphere will be located.

> `Sphere::new(center, radius, material)` : Creates the sphere with the specified center, radius, and the material applied to it. In this case, it’s a beautiful red color! ❤️

#### 🔗 Explore the Code Examples 📚

Want to dive deeper into the code? Here are some direct links to the relevant sections:

- ➡️ [Create a Plane](./src/scene/plane_scene.rs#L15-L23)📌 - Check out how to create a plane for your scene.
- ➡️ [Create a Sphere](./src/scene/sphere_scene.rs#L7-L16)📌 - Learn how to add spheres to your scene.
- ➡️ [Create a Cube](./src/scene/plane_scene.rs#L27-L31)📌 - Explore how cubes are added into the 3D environment.
- ➡️ [Create a Cylinder](./src/scene/cylinder_scene.rs#L14-L19)📌 - Explore how cylinder are added into the 3D environment.

#### 🌟 What’s Next? 🚀

Now that you’ve created your first sphere, it’s time to dive into adjusting the brightness of your scene! 🌞 By tweaking the lighting, you can give your objects a more dynamic and realistic appearance. In the next section, we will guide you through the process of changing the brightness in your ray tracer to make your scene shine just the way you want! ✨

Let’s brighten things up! 💡

### 2. Adjusting the Brightness 🌟

The brightness of the scene can be controlled by adjusting the light intensity. This controls how bright or dark your scene will appear, and it’s an essential part of creating the right mood and atmosphere for your 3D world.

- Example of Setting Up Light 💡

```rust
pub fn setup_light(intensity: f64) -> Light {
    Light {
        position: Vec3::new(0.8, 5.0, 0.0),
        color: Color::new(1.0, 1.0, 1.0),
        intensity,
    }
}
```

- intensity: This parameter determines the brightness of the light. The higher the intensity, the brighter the scene will be. 🌞 A low intensity value will make the scene darker, while a high intensity will make it shine brighter!

  ➡️ [Check intensity management](./src/lib.rs#L152)📌

- <span style="color: yellow;"> 🔍 Explanation
  > - Position: Specifies where the light is placed in 3D space. In this case, it’s positioned at (0.8, 5.0, 0.0).
  > - Color: The color of the light. In this example, we’ve set the light color to pure white (1.0, 1.0, 1.0). You can experiment with other colors to create different effects.
  > - Intensity: This defines how strong the light is. A higher intensity will increase the brightness of the scene, while a lower intensity will result in a dimmer scene.

#### 🔗 Explore the Code Examples 📚

Want to explore more about how light is set up in the scene? Here are direct links to relevant sections of the code:

➡️ [Setup Light](./src/lib.rs#L97-L103)📌 - This function demonstrates how to create and configure a light source with adjustable intensity.

#### What's Next? 🛠️

The next step involves moving the camera to adjust the viewpoint and explore the scene from different angles. By changing the camera’s position, you can get a better perspective on the objects in your 3D world. 🎥 Stay tuned for the camera movement setup!

### 3. Moving the Camera 🎥

You can move the camera to view the scene from different angles. Adjusting the camera's settings lets you change its position, orientation, and other properties such as focus distance and aperture, allowing you to capture the perfect perspective in your 3D world.

#### Example of Camera Setup 🎛️

```rust
pub fn setup_camera(settings: &RenderSettings) -> Camera {
    let lookfrom = Point3::new(5.0, 2.0, 5.0);// Camera position
    let lookat = Point3::new(0.0, 0.0, 0.0); // Point where camera is pointed.
    let vup = Point3::new(0.0, 1.0, 0.0); // Camera “up” vector, defines vertical orientation.
    let dist_to_focus = 100.0; // Focal length to capture the entire scene. Manage the zoom.
    let aperture = 0.0; // Open camera to configure focus .

    Camera::new(
        lookfrom,
        lookat,
        vup,
        30.0,
        settings.aspect_ratio,
        aperture,
        dist_to_focus,
    )
}
```

➡️ [Code Snippets](./src/lib.rs#L71-L95)📌

- **`lookfrom`**: The camera's position in 3D space.
- **`lookat`**: The point the camera should look at.
- **`vup`**: The camera's "up" direction, which helps set the orientation.

---

### 4. Adjustments and Enhancements 🎨

With the foundation of your scene set up, here are ways to customize and refine it:

- **Add More Objects** 🌌: Populate your scene by adding as many objects as you like! Use the same approach you used to create spheres and planes to introduce new shapes and models.
- **Adjust Lighting** 💡: Change the light intensity or color for darker, brighter, or differently colored effects that add depth and atmosphere to your scene. Try experimenting with the intensity parameter in the light setup.

- **Modify Camera Position** 🎥: Move the camera around the scene to capture various angles. Adjusting `lookfrom`, `lookat`, and `vup` allows you to view objects from new perspectives and discover hidden details.

## How to run 🧭

Clone the repository.

```bash
git clone https://learn.zone01dakar.sn/git/jgoudiab/rt.git
```

Tap on your terminal `make` to run the program with the makefile or `cargo run --release`.

## File structure 🖥️

```bash
./rt/
├── Cargo.lock
├── Cargo.toml
├── Docs
│   ├── Ressources
│   │   └── link.md
│   ├── audit.md
│   ├── instruction.md
│   └── taches.md
├── Readme.md
├── img
│   └── raytrace.png
├── license.md
├── makefile
├── output_scene.ppm
├── src
│   ├── lib.rs
│   ├── main.rs
│   ├── models
│   │   ├── color.rs
│   │   ├── constants.rs
│   │   ├── mod.rs
│   │   ├── ray.rs
│   │   └── vector.rs
│   ├── renderer
│   │   ├── material.rs
│   │   ├── mod.rs
│   │   └── ppm_output.rs
│   ├── scene
│   │   ├── camera.rs
│   │   ├── cylinder_scene.rs
│   │   ├── light.rs
│   │   ├── mod.rs
│   │   ├── objects
│   │   │   ├── cube.rs
│   │   │   ├── cylinder.rs
│   │   │   ├── hit.rs
│   │   │   ├── hittable_list.rs
│   │   │   ├── mod.rs
│   │   │   ├── plane.rs
│   │   │   └── sphere.rs
│   │   ├── plane_scene.rs
│   │   ├── scene1.rs
│   │   ├── scene2.rs
│   │   ├── scene3.rs
│   │   ├── scene5.rs
│   │   └── sphere_scene.rs
│   └── utils
│       ├── constants.rs
│       ├── display.rs
│       ├── helpers.rs
│       ├── mod.rs
│       └── settings.rs
└── task
    ├── audit.todo
    └── task.todo
```

## Illustrations 🖼️

---

Below is an example of an image which our ray tracer should be able to produce:

<div align="center">
    <img src="img/raytrace.png" alt="Example Image" width="500">
</div>

## Details

## Contributors 👥

Special thanks to all contributors to this project!

- [jgoudiab](https://learn.zone01dakar.sn/git/jgoudiab)
- [edieng](https://learn.zone01dakar.sn/git/edieng)
- [babacandiaye](https://learn.zone01dakar.sn/git/babacandiaye)
- [ousmasene](https://learn.zone01dakar.sn/git/ousmasene)
- [emalo](https://learn.zone01dakar.sn/git/emalo)
- [aliouniang](https://learn.zone01dakar.sn/git/aliouniang)

## Licence 📜

This project is licensed under the ZONE01 licence - see the [LICENSE](license.md) file for more details.

Any re-use without agreement is liable to a heavy fine.
Note: This project is for educational use only.

<a href="#top">Move to top</a>
