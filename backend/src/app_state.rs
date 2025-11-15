use serde::{Deserialize, Serialize};

use crate::camera::camera_state::CameraState;

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum SelectedMenu
{
    Settings,
    Live,
    Files,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AppState
{
    pub cameras : Vec<CameraState>,
    pub selected_camera : Option<String>,
    pub selected_menu : SelectedMenu,
}