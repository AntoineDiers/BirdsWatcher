use anyhow::Result;
use ffmpeg_sidecar::{child::FfmpegChild, command::FfmpegCommand};
use tokio::sync::Mutex;
use std::{path::PathBuf, str::FromStr, sync::Arc};

use crate::camera::camera_config::CameraConfig;


pub struct StreamSetupResult
{
    stream_file : String,
    stream_folder : String,
}

pub async fn spawn_hls_server(cam_config : CameraConfig, stream_url : Arc<Mutex<Option<String>>>) -> Result<FfmpegChild>
{
    let stream_setup_result = setup_stream(cam_config.clone()).await?;
    *stream_url.lock().await = Some(stream_setup_result.stream_file.clone());
    let (width, height) = cam_config.resolution.get_size();
    let child = FfmpegCommand::new().create_no_window()
        .input("-") 
        .args(["-c", "copy"])
        .args(["-s", &format!["{}x{}", width, height]]) // audio codec
        .args(["-hls_list_size", "5"])  // number of segments
        .args(["-hls_flags", "split_by_time+delete_segments"])  // force duration of segment + remove old segments
        .args(["-hls_base_url", &format!["https://asset.localhost/{}/", stream_setup_result.stream_folder]])
        .output(stream_setup_result.stream_file.clone())
        .spawn()?; 
    
    Ok(child)
}

async fn setup_stream(config : CameraConfig) -> Result<StreamSetupResult>
{
    // Compute the stream path
    let data_folder = config.data_folder.ok_or(anyhow::Error::msg(""))?;
    let stream_path = PathBuf::from_str(&data_folder)?.join("stream");
    let stream_path_string = stream_path.to_str().ok_or(anyhow::Error::msg(""))?.to_string();
    let stream_file_path = stream_path.join("stream.m3u8");
    let stream_file_path_string = stream_file_path.to_str().ok_or(anyhow::Error::msg(""))?.to_string();

    // Create the directory
    tokio::fs::create_dir_all(stream_path.clone()).await?;

    // Remove all stream files it contains
    let mut dir = tokio::fs::read_dir(stream_path).await?;
    while let Ok(Some(entry)) = dir.next_entry().await
    {
        let filename = entry.file_name();
        if let Some(filename_str) = filename.to_str()
        {
            if filename_str.ends_with(".ts") || filename_str.ends_with(".m3u8")
            {
                tokio::fs::remove_file(entry.path()).await?;
            }
        }
    }
    Ok(StreamSetupResult
    {
        stream_file : stream_file_path_string,
        stream_folder : stream_path_string
    })
}