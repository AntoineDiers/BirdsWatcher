use tokio::sync::broadcast;

use crate::camera::camera_config::CameraConfig;

#[derive(Clone)]
pub struct Resolution
{
    pub width : u32,
    pub height : u32,
}

pub struct FfmpegProcessInternalInterface
{
    pub input_data_receiver : broadcast::Receiver<Vec<u8>>,
    pub output_data_sender : broadcast::Sender<(Vec<u8>, Option<Resolution>)>,
    pub camera_config_receiver : broadcast::Receiver<CameraConfig>,
    pub active_receiver : broadcast::Receiver<bool>,
}

pub struct FfmpegProcessExternalInterface
{
    pub input_data_sender : broadcast::Sender<Vec<u8>>,
    pub output_data_receiver : broadcast::Receiver<(Vec<u8>, Option<Resolution>)>,
    pub camera_config_sender : broadcast::Sender<CameraConfig>,
    pub active_sender : broadcast::Sender<bool>,
}

pub struct FfmpegProcessInterface{}
impl FfmpegProcessInterface
{
    pub fn new(in_buffer_size : usize, out_buffer_size : usize) -> (FfmpegProcessExternalInterface, FfmpegProcessInternalInterface)
    {
        let (input_data_sender, input_data_receiver) = broadcast::channel(in_buffer_size);
        let (output_data_sender, output_data_receiver) = broadcast::channel(out_buffer_size);
        let (camera_config_sender, camera_config_receiver) = broadcast::channel(1);
        let (active_sender, active_receiver) = broadcast::channel(1);

        (FfmpegProcessExternalInterface{
                input_data_sender,
                output_data_receiver,
                camera_config_sender,
                active_sender
            },
        FfmpegProcessInternalInterface{
            input_data_receiver,
            output_data_sender,
            camera_config_receiver,
            active_receiver
        })
    }
}