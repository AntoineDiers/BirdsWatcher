use crate::{app_state::SelectedMenu, camera::camera_config::CameraConfig};

use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Debug)]
#[serde(tag = "type", content = "content")]
pub enum FrontendEvent
{
    // Camera
    AddCamera,
    EditCamera { camera_config : CameraConfig },
    RemoveCamera { camera_id : String },
    SelectCamera { camera_id : String },
    SelectMenu { menu : SelectedMenu },
    SelectRecording { recording_filepath : String },
    StartRecording,
    StopRecording,
    SaveScreenshot,
    RemoveUnarchivedRecordings { from_stamp : f64, to_stamp : f64 },
    ArchiveRecording { recording_filepath : String },
    UnarchiveRecording { recording_filepath : String },
}