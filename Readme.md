
<h1 align="center"> RT 🖼️</h1> <div style="text-align: center;">
<img alt="Rust" src="https://img.shields.io/badge/Rust-brown?logo=rust&amp;logoColor=white&amp;style=flat&amp;labelColor=2c3e50">

<img alt="Repository size" src="https://img.shields.io/badge/Repository size-3.3M-green">
<img alt="License" src="https://img.shields.io/badge/License-ZONE01-blue">

</div> <p align="center"> <a href="#Description 🎨">🎨 Description</a> &#xa0; | <a href="#Objectives 🎯">🎯 Objectives</a> &#xa0; | &#xa0; <a href="#🛠️Features">🛠️ Features</a> &#xa0; | &#xa0; <a href="#🧭How-to-run ">🧭 How to run </a> &#xa0; | &#xa0; <a href="#🖥️File-structure">🖥️ File structure</a> &#xa0; | &#xa0; <a href="#illustrations">🖼️ Illustrations</a> &#xa0; | &#xa0;  <a href="#Contributors">👥 Contributors</a> <br>

## Description 🎨
In this project, we will build a basic ray tracer that renders 3D scenes into 2D images using the ray tracing technique. Ray tracing simulates light rays as they interact with objects, capturing effects like shadows, reflections, and refractions, which will allow us to create realistic images.

Our ray tracer will be able to handle various geometric shapes, including spheres, cubes, flat planes, and cylinders. We will control object placement and adjust the camera’s position and angle to view the scene from different perspectives. Additionally, we’ll implement basic light management, including brightness and shadows, to enhance realism in our scenes.

The project will produce output images in .ppm format, a simple image format, allowing us to directly control the color values for each pixel. This approach will provide us with a clear understanding of how each element in the scene is calculated and rendered. Through this project, we aim to explore core principles in ray tracing, CGI, and the underlying mathematics of geometric transformations and light simulation.

## Objectives 🎯
In this project, we aim to create a basic ray tracer capable of rendering simple 3D scenes with realistic lighting and shading. Our ray tracer will generate images in .ppm format, displaying various objects and their interactions with light sources.

Our ray tracer will:

- Render a scene containing at least four different geometric shapes: a sphere, a cube, a flat plane, and a cylinder.
- Allow us to modify the position of each object, enabling flexible scene composition (e.g., moving a sphere to coordinates (1,1,1)).
- Provide the ability to view the same scene from different perspectives by adjusting the camera position and angle.
- Include basic lighting effects, such as brightness adjustments and shadow casting, to simulate realistic light interaction.

To demonstrate these capabilities, we will generate four images with the following scenarios:

- A scene with a single sphere.
- A scene containing a cube on a flat plane, rendered with reduced brightness.
- A scene with one of each object (sphere, cube, cylinder, and flat plane).
- The same scene as above but viewed from a different camera angle.

All images will have a resolution of 800x600 pixels. However, for testing, we recommend using lower resolutions to reduce rendering time.

---
## Features 🛠️


## How to run  🧭
Clone the repository.
```bash
git clone https://learn.zone01dakar.sn/git/jgoudiab/rt.git
```
Tap on your terminal ```make``` to run the program with the makefile or ```cargo run --release```.



## File structure 🖥️

```bash
rt/
├── src/
│   ├── main.rs 
│   ├── renderer/ 
│   │   ├── mod.rs 
│   │   ├── ray_tracer.rs  
│   │   └── ppm_output.rs 
│   ├── scene/ 
│   │   ├── mod.rs 
│   │   ├── scene.rs 
│   │   ├── camera.rs 
│   │   ├── light.rs
│   │   └── objects/ 
│   │       ├── mod.rs   
│   │       ├── sphere.rs 
│   │       ├── cube.rs    
│   │       ├── plane.rs       
│   │       └── cylinder.rs 
│   ├── math/
│   │   ├── mod.rs   
│   │   ├── vector.rs  
│   │   ├── ray.rs  
│   │   └── color.rs     
│   ├── utils/          
│   │   ├── mod.rs               
│   │   └── settings.rs          
└── README.md 
```

## Illustrations 🖼️
---
Below is an example of an image which our ray tracer should be able to produce:
<div align="center">
    <img src="img/raytrace.png" alt="Example Image" width="500">
</div>


## Details


## Contributors 👥
- [jgoudiab](https://learn.zone01dakar.sn/git/jgoudiab)
- [edieng](https://learn.zone01dakar.sn/git/edieng)
- [babacandiaye](https://learn.zone01dakar.sn/git/babacandiaye)
- [ousmasene](https://learn.zone01dakar.sn/git/ousmasene)
- [emalo](https://learn.zone01dakar.sn/git/emalo)
- [aliouniang](https://learn.zone01dakar.sn/git/aliouniang)

## Licence 📜
This project is licensed under the ZONE01 licence - see the LICENSE file for more details.

Any re-use without agreement is liable to a heavy fine.
Note: This project is for educational use only.

<a href="#top">Move to top</a>

