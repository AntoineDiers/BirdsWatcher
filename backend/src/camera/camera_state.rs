use serde::{Serialize, Deserialize};

use super::{camera_config::CameraConfig, recordings_list::RecordingsList};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CameraState
{
    pub stream_url : Option<String>,
    pub selected_recording : Option<String>,
    pub config : CameraConfig,
    pub recordings : RecordingsList,
    pub is_recording : bool,
    pub is_recording_manual : bool,
    pub is_connected : bool,
    pub movement_detection_score : f64,
}

impl CameraState
{
    pub fn new(config : Option<CameraConfig>) -> CameraState
    {
        CameraState
        {
            stream_url : None,
            selected_recording : None,
            config : config.unwrap_or(CameraConfig::new()),
            recordings : RecordingsList::new(),
            is_recording : false,
            is_recording_manual : false,
            is_connected : false,
            movement_detection_score : 0.,
        }
    }
}