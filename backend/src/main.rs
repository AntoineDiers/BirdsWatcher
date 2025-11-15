// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod config_file_handler;
mod frontend_events;
mod app;
mod frontend_interface;
mod app_startup;
mod app_state;
mod backend_events;
mod camera;
mod errors_handler;

use anyhow::{Error, Result};
use app::MyApp;
use backend_events::BackendEvent;
use errors_handler::ErrorsHandler;
use ffmpeg_sidecar::command::ffmpeg_is_installed;
use frontend_events::FrontendEvent;
use tokio::sync::mpsc::{Sender, Receiver};
use tokio::sync::Mutex;
use std::sync::Arc;
use tauri::{AppHandle, Manager};

fn on_frontend_event(event : tauri::Event, sender : &Sender<FrontendEvent>) -> Result<()>
{
    let p = event.payload().ok_or(Error::msg("Empty payload"))?;
    let e = serde_json::from_str(p)?;
    sender.try_send(e)?;
    Ok(())
}

async fn process_next_backend_event(receiver : &mut Receiver<BackendEvent>, app_handle : &AppHandle) -> Result<()>
{
    let backend_event = receiver.recv().await.ok_or(Error::msg("Channel was closed"))?;
    app_handle.emit_all("backend_event", backend_event)?;
    Ok(())
}

#[tokio::main]
async fn main() 
{
    if !ffmpeg_is_installed()
    {
        ffmpeg_sidecar::download::auto_download().unwrap();
    }

    let my_app : Arc<Mutex<Arc<Mutex<Option<MyApp>>>>> = Arc::new(Mutex::new(Arc::new(Mutex::new(None))));
    let my_app_clone = my_app.clone();

    let _ = tauri::Builder::default()
    .invoke_handler(tauri::generate_handler![])
    .plugin(tauri_plugin_single_instance::init(|_, _, _| {}))
    .setup(|app|
    {
        #[cfg(debug_assertions)]
        {
            let window = app.get_window("main").unwrap();
            window.open_devtools();
            window.close_devtools();
        }

        let errors_handler = Arc::new(Mutex::new(ErrorsHandler::new()));

        let app_handle = app.app_handle();
        tokio::spawn(async move
        {
            // Create the config dir
            let config_path = app_handle.path_resolver().app_config_dir().unwrap();
            std::fs::create_dir_all(config_path.clone()).unwrap();

            // Find the config file path
            let mut configfile_path = config_path.clone();
            configfile_path.push("config.json");

            // Start the application
            let (mut front_interface, a) = app_startup::startup(configfile_path, errors_handler.clone()).await;
            *my_app_clone.lock().await = a;

            // Listen for frontend events
            let front_to_back_sender = front_interface.front_to_back_sender.clone();
            app_handle.listen_global("frontend_event", move |event|
            {
                let _ = on_frontend_event(event, &front_to_back_sender);
            });

            tokio::spawn(async move
            {
                loop 
                {
                    let _ = process_next_backend_event(&mut front_interface.back_to_front_receiver, &app_handle).await;
                }
            });
        });
        Ok(())
    })
    .build(tauri::generate_context!()).unwrap()
    .run(move |_ , event|
    {
        if let tauri::RunEvent::Exit = event
        {
            let clone = my_app.clone();
            let handle = tokio::runtime::Handle::current().spawn_blocking(move || 
            {
                clone.blocking_lock().blocking_lock().take();
            });
            while !handle.is_finished(){}
        }
    });
}
