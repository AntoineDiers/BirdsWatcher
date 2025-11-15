
use std::collections::HashMap;
use std::path::PathBuf;
use futures::Future;
use tokio::sync::mpsc;
use futures::future::join_all;
use std::sync::Arc;
use tokio::sync::Mutex;

use crate::app_state::{AppState, SelectedMenu};
use crate::camera::camera_config::CameraConfig;
use crate::camera::Camera;
use crate::backend_events::BackendEvent;
use crate::config_file_handler::{AppConfig, ConfigFileHandler};
use crate::errors_handler::{ErrorSource, ErrorsHandler};
use crate::frontend_events::FrontendEvent;

pub struct MyApp
{
    cameras : HashMap<String, Arc<Mutex<Camera>>>,
    selected_camera : Arc<Mutex<Option<String>>>,
    selected_menu : Arc<Mutex<SelectedMenu>>,
    config_file_handler : ConfigFileHandler,
    back_to_front_sender : mpsc::Sender<BackendEvent>,
    errors_handler : Arc<Mutex<ErrorsHandler>>,
}

impl MyApp
{

    // ----------------------------------------------------------------
    //                          CONSTRUCTOR
    // ----------------------------------------------------------------

    pub async fn new(configfile_path : PathBuf, 
        back_to_front_sender : mpsc::Sender<BackendEvent>, 
        errors_handler : Arc<Mutex<ErrorsHandler>>) -> MyApp
    {
        let config_file_handler = ConfigFileHandler::new(configfile_path);
        let app_config = config_file_handler.load().await.unwrap_or(AppConfig::new());
        
        let selected_camera = Arc::new(Mutex::new(app_config.selected_camera));
        let selected_menu = Arc::new(Mutex::new(SelectedMenu::Live));

        let mut cameras = HashMap::new();
        for cam_config in app_config.cameras_configs
        {
            cameras.insert(cam_config.id.clone(), Arc::new(Mutex::new(
                Camera::new(
                    Some(cam_config), 
                    selected_camera.clone(), 
                    selected_menu.clone(),
                    errors_handler.clone()).await)));
        }

        MyApp
        {
            cameras,
            selected_camera,
            selected_menu,
            config_file_handler,
            back_to_front_sender,
            errors_handler
        }
    }

    // ----------------------------------------------------------------
    //                          UPDATE CALLBACK
    // ----------------------------------------------------------------

    pub async fn on_1hz_timer(&mut self)
    {
        join_all(self.cameras.values().map(|cam| async 
        {
            cam.lock().await.update().await;
        })).await;
        self.send_state_to_front().await;
    }
    
    // ----------------------------------------------------------------
    //                          COMM WITH FRONT
    // ----------------------------------------------------------------

    pub async fn on_frontend_event(&mut self, event : FrontendEvent)
    {
        match event 
        {
            FrontendEvent::AddCamera => { self.on_add_camera().await; },   
            FrontendEvent::EditCamera { camera_config } => { self.on_edit_camera(&camera_config).await; },
            FrontendEvent::RemoveCamera { camera_id } => { self.on_remove_camera(&camera_id).await; },
            FrontendEvent::SelectCamera { camera_id } => { self.on_select_camera(camera_id).await; },
            FrontendEvent::SelectMenu { menu } => { self.on_set_selected_menu(menu).await },
            FrontendEvent::SelectRecording { recording_filepath } => { self.on_select_recording(recording_filepath).await }
            FrontendEvent::RemoveUnarchivedRecordings { from_stamp, to_stamp } => { self.on_remove_unarchived_recordings(from_stamp, to_stamp).await },
            FrontendEvent::ArchiveRecording { recording_filepath } => { self.on_archive_recording(recording_filepath).await },
            FrontendEvent::UnarchiveRecording { recording_filepath } => { self.on_unarchive_recording(recording_filepath).await },
            FrontendEvent::SaveScreenshot => { self.on_save_screenshot().await },
            FrontendEvent::StartRecording => { self.on_start_recording().await },
            FrontendEvent::StopRecording => { self.on_stop_recording().await },
        }

        self.send_state_to_front().await;
    }

    async fn get_state(&self) -> AppState
    {
        AppState
        {
            cameras : join_all(self.cameras.values().map(|cam| async {
                cam.lock().await.state.clone()
            })).await,
            selected_camera : self.selected_camera.lock().await.clone(),
            selected_menu : self.selected_menu.lock().await.clone(),
        }
    }

    pub async fn send_state_to_front(&self)
    {
        let event = BackendEvent::SendState { app_state: self.get_state().await };
        if let Err(e) = self.back_to_front_sender.try_send(event)
        {
            self.errors_handler.lock().await.on_error(ErrorSource::Global, 
                format!("Echec dans l'envoi de l'état au front : {}", e.to_string()));
        }
    }

    // ----------------------------------------------------------------
    //                          MENUS NAVIGATION
    // ----------------------------------------------------------------

    async fn on_set_selected_menu(&mut self, selected_menu : SelectedMenu)
    {
        *self.selected_menu.lock().await = selected_menu;
        self.on_1hz_timer().await;
    }

    // ----------------------------------------------------------------
    //                          CAMERA SELECTION
    // ----------------------------------------------------------------

    async fn on_add_camera(&mut self)
    {
        let cam = Arc::new(Mutex::new(Camera::new(
            None, 
            self.selected_camera.clone(), 
            self.selected_menu.clone(),
            self.errors_handler.clone()).await));
        let id = cam.lock().await.state.config.id.clone();
        self.cameras.insert(id, cam);
        self.save_config().await;
    }

    async fn on_remove_camera(&mut self, camera_id : &String)
    {
        if self.cameras.remove(camera_id).is_none()
        {
            self.errors_handler.lock().await.on_error(ErrorSource::Global, 
                "Impossible de supprimer une caméra qui n'existe pas".to_string())
        }
        self.save_config().await;
    }

    async fn on_select_camera(&mut self, camera_id : String)
    {
        if self.cameras.contains_key(&camera_id)
        {
            *self.selected_camera.lock().await = Some(camera_id);
        }
        else 
        {
            self.errors_handler.lock().await.on_error(ErrorSource::Global, 
                "Impossible de sélectionner une caméra qui n'existe pas".to_string())    
        }
        self.save_config().await;
    }

    // ----------------------------------------------------------------
    //                          SETTINGS MENU
    // ----------------------------------------------------------------

    async fn on_edit_camera(&mut self, camera_config : &CameraConfig)
    {
        if let Some(cam) = self.cameras.get_mut(&camera_config.id)
        {
            cam.lock().await.set_config(camera_config.clone()).await;
        }
        else 
        {
            self.errors_handler.lock().await.on_error(ErrorSource::Global, 
                "Impossible d'éditer une caméra qui n'existe pas".to_string())
        }
        self.save_config().await;
    }

    // ----------------------------------------------------------------
    //                          LIVE MENU
    // ----------------------------------------------------------------

    async fn on_start_recording(&mut self)
    {
        self.apply_on_selected_cam(|cam| async move
        {
            cam.lock().await.on_start_recording().await;
        }).await;
    }

    async fn on_stop_recording(&mut self)
    {
        self.apply_on_selected_cam(|cam| async move
        {
            cam.lock().await.on_stop_recording().await;
        }).await;
    }

    async fn on_save_screenshot(&mut self)
    {
        self.apply_on_selected_cam(|cam| async move
        {
            cam.lock().await.on_save_screenshot().await;
        }).await;
    }

    // ----------------------------------------------------------------
    //                          RECORDINGS MENU
    // ----------------------------------------------------------------

    async fn on_select_recording(&mut self, recording_filepath : String)
    {
        
        self.apply_on_selected_cam(move |cam| 
        {
            let filepath_clone = recording_filepath.clone();
            async move
            {
                cam.lock().await.select_recording(filepath_clone);
            }
        }).await;
    }

    async fn on_remove_unarchived_recordings(&mut self, from_stamp : f64, to_stamp : f64)
    {
        self.apply_on_selected_cam(move |cam| 
        {
            async move
            {
                cam.lock().await.remove_unarchived_recording(from_stamp, to_stamp).await;
            }
        }).await;
    }

    async fn on_archive_recording(&mut self, recording_filepath : String)
    {
        self.apply_on_selected_cam(move |cam| 
        {
            let filepath_clone = recording_filepath.clone();
            async move
            {
                cam.lock().await.move_recording(filepath_clone, true).await;
            }
        }).await;
    }

    async fn on_unarchive_recording(&mut self, recording_filepath : String)
    {
        self.apply_on_selected_cam(move |cam| 
        {
            let filepath_clone = recording_filepath.clone();
            async move
            {
                cam.lock().await.move_recording(filepath_clone, false).await;
            }
        }).await;
    }

    // ----------------------------------------------------------------
    //                          UTILS
    // ----------------------------------------------------------------

    async fn apply_on_selected_cam<F, Fut>(&mut self, f : F)
        where F : Fn(Arc<Mutex<Camera>>) -> Fut + Send + 'static,
              Fut : Future<Output = ()> + Send + 'static
    {
        let selected_cam = self.selected_camera.lock().await.clone();
        if let Some(cam_id) = selected_cam
        {
            if let Some(cam) = self.cameras.get_mut(&cam_id)
            {
                f(cam.clone()).await;
                return;
            }
        }
        self.errors_handler.lock().await.on_error(ErrorSource::Global, 
            "Caméra sélectionnée invalide".to_string());
    }

    async fn save_config(&self)
    {
        let config = AppConfig
        {
            selected_camera : self.selected_camera.lock().await.clone(),
            cameras_configs : join_all(self.cameras.values().map(|cam| async 
                {cam.lock().await.state.config.clone()})).await,
        };
        if let Err(e) = self.config_file_handler.save(&config).await
        {
            self.errors_handler.lock().await.on_error(ErrorSource::Global, 
                format!("Echec d'enregistrement de la configuration : {}", e.to_string()));
        }
    }

}