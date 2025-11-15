# BirdsWatcher



BirdsWatcher is a Windows application that connects to IP Cameras and allows you to :
- View live video feed
- Record video clips
- Automatically record when movement is detected

> :warning: Only RTSP is currently supported

<img src="preview.png" width="700"/>

### Build

You first need a working Rust environment

> https://doc.rust-lang.org/cargo/getting-started/installation.html

Then, simply :

> cargo build --release

The executable is then under **backend/target/release**