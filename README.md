![Banner](Banner.png)

# Rende-rs

Rende-rs is an ECS based 3D rendering engine made with Rust and [wgpu](https://wgpu.rs).

An example application built with Rende can be found [here](https://rende-rs.draedon.xyz). Use WASD, Space, and Left Shift to move the camera. The site requires [WebGL2](https://get.webgl.org/webgl2/), which is [widely available across all major browsers](https://caniuse.com/?search=webgl2).

## Required Software

- [Rust](https://rust-lang.org) >= v1.90.0
- [wasm-pack](https://wasm-bindgen.github.io/wasm-pack/) for web builds
- One of the backends supported by [wgpu](https://wgpu.rs): [Vulkan](https://www.vulkan.org), [Metal](https://developer.apple.com/metal/), [DirectX12](https://support.microsoft.com/en-us/windows/hardware/display-graphics/how-to-install-the-latest-version-of-directx), or [OpenGL ES](https://www.khronos.org/opengles/)

## Building & Running from Source

1. Clone this repository: `git clone https://github.com/Draedon123/Rende-rs.git`
2. To build the Rende library, `cd` into the `crates/rende-core` directory with `cd rende` and run `cargo build -r`
3. To build the demo, run the provided script with `./scripts/build_web_demo.sh`. The webpage will be built in `demo_web`
4. To run the web demo, host `demo_web/index.html` with any method. A `./scripts/start_dev_server.sh` script has been provided to automatically start a HTTP server with Python 3. The port defaults to `8080`, but can be overwritten by passing in an alternate port as an argument, e.g., `./scripts/start_dev_server.sh 1234` to open the server on port `1234`.
5. To run the native demo, `cd` into `demo` with `cd demo` and run `cargo run -r`

# License

Except for the files below, this repository is licensed under the [Apache License, Version 2.0](LICENSE-APACHE) or the [MIT License](LICENSE-MIT), at your option.

- The [pavement texture](demo/assets/pavement.jpg) is from [Poly Haven](https://polyhaven.com/a/pavement_03) and is licensed under [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/).
- The original [dragon model](demo/assets/stanford_dragon.obj) is courtesy of the [Stanford Computer Graphics Laboratory](https://graphics.stanford.edu/data/3Dscanrep/). This repository uses a [compressed version](https://github.com/alecjacobson/common-3d-test-models/blob/master/data/xyzrgb_dragon.obj) from the [common-3d-test-models](https://github.com/alecjacobson/common-3d-test-models) GitHub repository by [Alec Jacobson](https://github.com/alecjacobson). Neither version of the dragon model is explicitly licensed.
