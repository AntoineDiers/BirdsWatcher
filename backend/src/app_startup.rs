use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::Mutex;

use crate::errors_handler::ErrorsHandler;
use crate::{app::MyApp, frontend_interface::FrontendInterface};
use crate::frontend_interface::create_front_interface;

pub async fn startup(configfile_path : PathBuf, errors_handler : Arc<Mutex<ErrorsHandler>>) -> (FrontendInterface, Arc<Mutex<Option<MyApp>>>)
{
    let (front_interface, mut back_interface) = create_front_interface();

    let back_to_front_sender = back_interface.back_to_front_sender.clone();
    let app = MyApp::new(configfile_path, back_to_front_sender, errors_handler).await;
    let mutexed_app = Arc::new(Mutex::new(Some(app)));

    let app_clone = mutexed_app.clone();
    tokio::spawn(async move
    {
        while let Some(event) = back_interface.front_to_back_receiver.recv().await
        {
            match app_clone.lock().await.as_mut()
            {
                Some(app) => { app.on_frontend_event(event).await; },
                None => { break; }
            }
        }
    });

    let app_clone = mutexed_app.clone();
    tokio::spawn(async move
    {
        let mut interval = tokio::time::interval(Duration::from_secs(1));
        loop
        {
            interval.tick().await;
            let mut unlocked_app = app_clone.lock().await;
            match unlocked_app.as_mut()
            {
                Some(app) => {app.on_1hz_timer().await;},
                None => {return;}
            }
        }
    });

    (front_interface, mutexed_app)
} 