use serde::{Serialize, Deserialize};

use crate::app_state::AppState;

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(tag = "type", content = "content")]
pub enum BackendEvent
{
    SendState{ app_state : AppState }
}