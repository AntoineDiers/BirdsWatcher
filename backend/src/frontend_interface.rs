use tokio::sync::mpsc;

use crate::{backend_events::BackendEvent, frontend_events::FrontendEvent};

pub struct FrontendInterface
{
    pub front_to_back_sender : mpsc::Sender<FrontendEvent>,
    pub back_to_front_receiver : mpsc::Receiver<BackendEvent>,
}

pub struct BackendInterface
{
    pub front_to_back_receiver : mpsc::Receiver<FrontendEvent>,
    pub back_to_front_sender : mpsc::Sender<BackendEvent>,
}

pub fn create_front_interface() -> (FrontendInterface, BackendInterface)
{
    let (front_to_back_sender, front_to_back_receiver) = mpsc::channel(100);
    let (back_to_front_sender, back_to_front_receiver) = mpsc::channel(100);
    (FrontendInterface{ front_to_back_sender, back_to_front_receiver}, BackendInterface{front_to_back_receiver, back_to_front_sender})
}