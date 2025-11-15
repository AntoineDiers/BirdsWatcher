use anyhow::{Result, Error};
use ffmpeg_sidecar::{child::FfmpegChild, command::FfmpegCommand};

use crate::camera::camera_config::CameraConfig;

pub fn spawn_rtsp_client(cam_config : CameraConfig) -> Result<FfmpegChild>
{
    let (width, height) = cam_config.resolution.get_size();
    let ip = cam_config.ip.ok_or(Error::msg("Ip not configured"))?;
    let username = cam_config.username.ok_or(Error::msg("Username not configured"))?;
    let password = cam_config.password.ok_or(Error::msg("Password not configured"))?;
    Ok(FfmpegCommand::new().create_no_window()
        .args(["-rtsp_transport","tcp"]) 
        .args(["-i", &format!["rtsp://{}:{}@{}", username, password, ip]])
        .args(["-c:a", "aac"]) // audio codec
        .args(["-b:a", "160000"]) // audio bitrate
        .args(["-ac", "2"]) // ?
        .args(["-profile:v", "high"])
        .args(["-s", &format!["{}x{}", width, height]])
        .args(["-c:v", "libx264"]) // video encoding
        .args(["-b:v", "3000000"])  // video bitrate
        .args(["-bf", "0"])  // 0 Bframes
        .args(["-g", "10"])  // ?
        .args(["-f", "hls"])
        .output("-") 
        .spawn()?)
}