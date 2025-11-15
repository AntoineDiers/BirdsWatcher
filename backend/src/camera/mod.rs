pub mod camera_config;
pub mod camera_state;
pub mod recordings_list;
pub mod movement_detector;
pub mod ffmpeg;

use std::{path::PathBuf, str::FromStr, sync::Arc};

use crate::{app_state::SelectedMenu, errors_handler::{ErrorSource, ErrorsHandler}};
use ffmpeg::FfmpegHandler;

use anyhow::{Error, Result};
use camera_config::CameraConfig;
use camera_state::CameraState;
use movement_detector::MovementDetector;
use recordings_list::RecordingsList;
use tokio::sync::Mutex;
use chrono::{Datelike, Local, Timelike};

pub struct Camera
{
    pub state : CameraState,
    pub ffmpeg_handler : FfmpegHandler,
    pub selected_camera : Arc<Mutex<Option<String>>>,
    pub selected_menu : Arc<Mutex<SelectedMenu>>,
    pub movement_detector : Arc<Mutex<MovementDetector>>,
    pub errors_handler : Arc<Mutex<ErrorsHandler>>,
}

impl Camera
{
    // -------------------------------------------------------------------
    // Constructor
    // -------------------------------------------------------------------

    pub async fn new(
        config : Option<CameraConfig>, 
        selected_camera : Arc<Mutex<Option<String>>>,
        selected_menu : Arc<Mutex<SelectedMenu>>,
        errors_handler : Arc<Mutex<ErrorsHandler>>) -> Camera
    {
        let ffmpeg_handler = FfmpegHandler::new();
        let state = CameraState::new(config);
        let movement_detector = MovementDetector::new(
            ffmpeg_handler.get_frames_receiver(), 
            state.config.clone(), 
            errors_handler.clone());

        let mut res = Camera
        {
            state,
            ffmpeg_handler,
            selected_camera,
            selected_menu,
            movement_detector,
            errors_handler,
        };

        res.update().await;
        res
    }

    // -------------------------------------------------------------------
    // Configuration
    // -------------------------------------------------------------------

    pub async fn set_config(&mut self, config : CameraConfig)
    {
        self.state.config = config.clone();
        self.update().await;
    }

    // -------------------------------------------------------------------
    // Periodic update
    // -------------------------------------------------------------------

    pub async fn update(&mut self)
    {
        let selected_menu = self.selected_menu.lock().await.clone();
        let is_camera_selected = self.selected_camera.lock().await.clone() == Some(self.state.config.id.clone());

        // Connection state
        self.state.is_connected = self.movement_detector.lock().await.is_receiving_data();

        // Recordings
        match is_camera_selected && selected_menu == SelectedMenu::Files
        {
            true => {self.scan_recordings().await},
            false => {self.state.selected_recording = None;}
        }

        // Recording
        if !(is_camera_selected && selected_menu != SelectedMenu::Files) 
        { 
            self.state.is_recording_manual = false; 
        }
        self.movement_detector.lock().await.set_config(self.state.config.clone());
        let _ = self.movement_detector.lock().await.update(self.state.is_recording_manual).await;
        self.state.is_recording = self.movement_detector.lock().await.is_recording();
        self.state.movement_detection_score = self.movement_detector.lock().await.get_movement_detection_score();

        self.ffmpeg_handler.set_camera_config(self.state.config.clone()).await;
        self.state.stream_url = self.ffmpeg_handler.get_stream_url().await;
    }

    // -------------------------------------------------------------------
    // Livestream controls
    // -------------------------------------------------------------------

    pub async fn on_start_recording(&mut self)
    {
        self.state.is_recording_manual = true;
        self.update().await;
    }

    pub async fn on_stop_recording(&mut self)
    {
        self.state.is_recording_manual = false;
        self.update().await;
    }

    pub async fn on_save_screenshot(&mut self)
    {
        if let Err(e) = self.save_screenshot().await
        {
            self.on_error(format!("Echec de la capture d'écran : {}", e.to_string())).await;
        }
    }

    async fn save_screenshot(&mut self) -> Result<()>
    {
        let img = self.movement_detector.lock().await.get_last_frame()
        .ok_or(Error::msg("Pas de vidéo reçue"))?;
        let filepath = self.get_screenshot_filepath()?;
        img.save(filepath)?;
        Ok(())
    }

    fn get_screenshot_filepath(&self) -> Result<String>
    {
        let base_folder_string = self.get_data_folder()?;
        let save_path = PathBuf::from_str(&base_folder_string)?;

        let datetime = Local::now();
        let filename = format!("{:02}-{:02}-{}_{:02}h{:02}m{:02}s.jpeg", 
            datetime.year(), datetime.month(), datetime.day(),
            datetime.hour(), datetime.minute(), datetime.second());
        let file_path = save_path.join(filename);
        Ok(file_path.to_str().ok_or(Error::msg("Nom de fichier du screenshot invalide"))?.to_string())
    }

    // -------------------------------------------------------------------
    // Recordings controls
    // -------------------------------------------------------------------

    async fn scan_recordings(&mut self)
    {
        if let Err(e) = self.scan_recordings_impl().await
        {
            self.on_error(format!("Echec du scan des fichiers vidéo : {}", e.to_string())).await;
        }
    }

    async fn scan_recordings_impl(&mut self) -> Result<()>
    {
        self.state.recordings = RecordingsList::new();
        let base_folder_string = self.get_data_folder()?;
        self.state.recordings = RecordingsList::load(&base_folder_string).await?;
        Ok(())        
    }

    pub async fn remove_unarchived_recording(&mut self, from_stamp : f64, to_stamp : f64)
    {
        if let Err(e) = self.state.recordings.remove_unarchived_recordings(from_stamp, to_stamp).await
        {
            self.on_error(format!("Echec de la suppression : {}", e.to_string())).await;
        }
        self.scan_recordings().await;
    }

    pub fn select_recording(&mut self, filepath_string : String)
    {
        self.state.selected_recording = Some(filepath_string);
    }

    pub async fn move_recording(&mut self, filepath_string : String, archive : bool)
    {
        match self.get_data_folder()
        {
            Ok(base_folder_string) => 
            {
                if let Err(e) = self.state.recordings.move_recording(filepath_string, base_folder_string, archive).await
                {
                    self.on_error(format!("Echec du déplacement de l'enregistrement : {}", e.to_string())).await;
                }
            },
            Err(e) => 
            {
                self.on_error(e.to_string()).await;
            }
        }
        self.scan_recordings().await;
    }

    // -------------------------------------------------------------------
    // Utils
    // -------------------------------------------------------------------

    fn get_data_folder(&self) -> Result<String>
    {
        self.state.config.data_folder.clone().ok_or(
            Error::msg("Aucun chemin d'enregistrement n'est configuré pour cette caméra"))
    } 

    async fn on_error(&mut self, message : String)
    {
        let name = self.state.config.name.clone();
        self.errors_handler.lock().await.on_error(ErrorSource::Camera { name }, message);
    }
}