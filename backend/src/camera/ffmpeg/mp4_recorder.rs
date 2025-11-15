use std::{path::PathBuf, str::FromStr};

use anyhow::{Error, Result};
use ffmpeg_sidecar::{child::FfmpegChild, command::FfmpegCommand};

use crate::camera::camera_config::CameraConfig;

pub async fn spawn_mp4_recorder(cam_config : CameraConfig) -> Result<FfmpegChild>
{
    let filename = setup_recording(cam_config.clone()).await?;
    let (width, height) = cam_config.resolution.get_size();

    Ok(FfmpegCommand::new().create_no_window()
        .input("-") 
        .args(["-c", "copy"])
        .args(["-map", "0"])
        .args(["-segment_time", &format!("{}", cam_config.clips_duration)])
        .args(["-f", "segment"])
        .args(["-reset_timestamps", "1"])
        .args(["-s", &format!["{}x{}", width, height]])
        .output(filename)
        .spawn()?)
}

async fn setup_recording(config : CameraConfig) -> Result<String>
{
    let filename = "recording%10d.mp4";
    let mut path = PathBuf::from_str(&config.data_folder.ok_or(Error::msg("invalid data folder"))?)?;
    path = path.join("recordings_buffer");
    tokio::fs::create_dir_all(path.clone()).await?;
    let filepath = path.join(filename);
    Ok(filepath.to_str().ok_or(Error::msg("invalid recording filename"))?.to_string())
}