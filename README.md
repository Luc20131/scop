*This project has been created as part of the 42 curriculum by lrichaud*

# scop

## Description

`scop` is a 3D rendering project written in Rust.

The goal of this project is to load a 3D model from a Wavefront OBJ file, parse
its contents, and display the model in a graphical window. It explores core
computer-graphics concepts such as geometry loading, transformations,
projections, and rendering with OpenGL.

The program also supports companion Wavefront MTL (`.mtl`) files, which define
the materials associated with an OBJ model, such as colors, textures, and other
surface properties.

The project uses Cargo to manage dependencies, compilation, testing, and
execution. Cargo conventionally uses `Cargo.toml` at the project root and
`src/` for source code. [The Cargo Book](https://doc.rust-lang.org/cargo/guide/project-layout.html)

## Features

- ✅ Loading and parsing Wavefront OBJ (`.obj`) files.
- ✅ Rendering a 3D model in a graphical window.
- ✅ Loading sample models from the `resources/` directory.
- ✅ Loading dragged and droped `.obj` files in the window.
- ✅ Handling vertices, faces, and texture coordinates.
- ✅ Model transformations: translation, rotation, and scaling.
- ✅ Loading and parsing Wavefront Material Template Library (`.mtl`) files.
- ✅ Applying materials defined in MTL files to the corresponding OBJ faces.
- ✅ Support for `map_Kd` diffuse texture maps defined in MTL files.
- ✅ Support for `map_d` transparency/alpha texture maps defined in MTL files.
- 🔁 Support for `map_bump` bump/normal texture maps defined in MTL files.
- ✅ Keyboard input handling.
- 🔁 Mouse input handling
- ✅ Simple gamepad input handling.
- ✅ Error handling for invalid or unreadable model files.

## Instructions

### Prerequisites

This project requires Rust and Cargo. The recommended installation method is
through [rustup](https://rustup.rs/).

Check that Rust and Cargo are available:

```bash
rustc --version
cargo --version
```

### Build

From the repository root — the directory that contains `Cargo.toml` — build the
project with:

```bash
cargo build
```

To build an optimized release version:

```bash
cargo build --release
```

Cargo is Rust’s build system and package manager; it resolves dependencies and
builds the package. [The Rust Programming Language](https://doc.rust-lang.org/book/ch01-03-hello-cargo.html)

### Run

Run the project with Cargo:

```bash
cargo run -- [path_to_model.obj]
```

Arguments written after `--` are forwarded to the application binary.
[The Cargo Book](https://doc.rust-lang.org/cargo/commands/cargo-run.html)

Sample models and other example resources are located in the `resources/`
directory.

```bash
cargo run -- resources/[model_name].obj
```

For example, if `resources/` contains `cube.obj`:

```bash
cargo run -- resources/cube.obj
```

### Optimized Execution

To run the optimized release build:

```bash
cargo run --release -- resources/[model_name].obj
```

### Tests

Run the automated tests with:

```bash
cargo test
```

## Usage

The program expects the path to an OBJ file as its argument:

```bash
cargo run -- resources/[model_name].obj
```

Once the file is loaded successfully, the program opens a window and renders
the selected 3D object.

| Key / Action | Effect |
|---|---|
| `[to be completed]` | `[for example: rotate the model]` |
| `[to be completed]` | `[for example: move the camera]` |
| `[to be completed]` | `[for example: close the application]` |

> Replace this table with the actual controls implemented in the project.

## Project Structure

```text
.
├── Cargo.toml
├── Cargo.lock
├── README.md
├── resources/
│   ├── 42.mtl
│   ├── 42.obj
│   └── <file_name>
│       ├── <obj_name>.obj
│       ├── <obj_name>.mtl
│       ├── <texture_name_defined_in_mtl>.bmp
│       ├── ...
│       └── <texture_name_defined_in_mtl>.bmp
└── src/
    ├── main.rs
    ├── graphics
    ├── maths
    ├── utils
    └── parsers
```

- `Cargo.toml` contains package metadata and dependencies.
- `src/` contains the Rust source code.
- `resources/` contains sample OBJ files and any other assets used for manual
  testing or demonstrations.
- `target/` is generated automatically by Cargo and should generally not be
  committed to version control.

## Technical Choices

- **Language:** Rust.
- **Build and package manager:** Cargo.
- **Graphics API:** OpenGL / glfw.
- **Model and material formats:** Wavefront OBJ (`.obj`) and Material Template
  Library (`.mtl`)
- **Texture support:**
  - BMP image format (24 bpp and 32 bpp) for texture data.
  - `map_Ka` ambient texture maps. 
  - `map_Kd` diffuse texture maps.
  - `map_d` transparency/alpha texture maps.
  - `map_bump` bump/normal texture maps.
- **Error handling:** Rust `Result` types and explicit error messages.
- **Assets:** Sample resources stored in `resources/`.

## Resources

### Documentation and References

- [The Rust Programming Language](https://doc.rust-lang.org/book/): primary
  reference for Rust concepts, including ownership, modules, collections, and
  error handling.
- [The Cargo Book](https://doc.rust-lang.org/cargo/): official Cargo
  documentation, used for building, running, and testing the project.
- [The OpenGL Wiki](https://www.khronos.org/opengl/wiki/): documentation on
  OpenGL concepts and the graphics pipeline.
- [LearnOpenGL](https://learnopengl.com/): tutorials covering 3D rendering
  basics, shaders, matrices, and textures.
- [Wavefront OBJ file format](https://en.wikipedia.org/wiki/Wavefront_.obj_file):
  general reference for the OBJ file structure.
- [Wavefront Material Template Library (MTL) File Format](https://www.loc.gov/preservation/digital/formats/fdd/fdd000508.shtml):
  reference for MTL files and material definitions associated with OBJ models.

### AI Usage

AI was used in a limited and transparent way for:

- Structuring and proofreading this `README.md`.
- Clarifying concepts related to Rust, Cargo, OpenGL, and the OBJ file format.
- Suggesting debugging approaches for compilation or runtime errors.
- Reviewing parts of the code for readability and possible error-handling
  improvements.

AI was not used as a substitute for understanding the project. All integrated
code was reviewed, understood, adapted, compiled, and manually tested.
