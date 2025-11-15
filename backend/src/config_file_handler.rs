
use std::path::PathBuf;
use tokio::fs::OpenOptions;
use tokio::io::AsyncReadExt;

use anyhow::Result;
use serde::{Serialize, Deserialize};

use crate::camera::camera_config::CameraConfig;

#[derive(Serialize, Deserialize)]
pub struct AppConfig
{
    pub selected_camera : Option<String>,
    pub cameras_configs : Vec<CameraConfig>,
}

impl AppConfig
{
    pub fn new() -> AppConfig
    {
        AppConfig
        {
            selected_camera : None,
            cameras_configs : vec![]
        }
    }
}


#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ConfigFileHandler
{
    configfile_path : PathBuf,
}

impl ConfigFileHandler
{
    pub fn new(configfile_path : PathBuf) -> ConfigFileHandler
    {
        ConfigFileHandler { configfile_path }
    }

    pub async fn load(&self) -> Result<AppConfig>
    {
        let mut f = OpenOptions::new().write(true).read(true).create(true).open(self.configfile_path.clone()).await?;
        let mut data = String::new();
        f.read_to_string(&mut data).await?;
        let config = serde_json::from_str(&data)?;
        Ok(config)
    }

    pub async fn save(&self, config : &AppConfig) -> Result<()>
    {        
        tokio::fs::write(self.configfile_path.clone(), serde_json::to_string_pretty(config)?.as_bytes()).await?;
        Ok(())
    }
}