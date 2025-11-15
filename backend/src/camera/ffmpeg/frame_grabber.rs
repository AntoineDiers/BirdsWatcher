use anyhow::Result;
use ffmpeg_sidecar::{child::FfmpegChild, command::FfmpegCommand};

use crate::camera::camera_config::CameraConfig;

pub fn spawn_frame_grabber(cam_config : CameraConfig) -> Result<FfmpegChild>
{
    let (width, height) = cam_config.resolution.get_size();
    Ok(FfmpegCommand::new().create_no_window()
        .input("-")
        .args(["-s", &format!["{}x{}", width, height]])
        .rawvideo()
        .spawn()?)
}