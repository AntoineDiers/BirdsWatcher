mod ffmpeg_process;
mod rtsp_client;
mod frame_grabber;
mod hls_server;
mod mp4_recorder;
pub mod ffmpeg_process_interface;

use crate::camera::camera_config::CameraConfig;

use std::sync::Arc;
use ffmpeg_process_interface::{FfmpegProcessExternalInterface, FfmpegProcessInterface, Resolution};
use tokio::sync::{broadcast, Mutex};
use ffmpeg_process::FfmpegProcess;

pub struct FfmpegHandler
{
    rtsp_client : Arc<Mutex<Option<FfmpegProcess>>>,
    frame_grabber : Arc<Mutex<Option<FfmpegProcess>>>,
    mp4_recorder : Arc<Mutex<Option<FfmpegProcess>>>,
    hls_server : Arc<Mutex<Option<FfmpegProcess>>>,
    rtsp_client_interface : FfmpegProcessExternalInterface,
    frame_grabber_interface : FfmpegProcessExternalInterface,
    mp4_recorder_interface : FfmpegProcessExternalInterface,
    hls_server_interface : FfmpegProcessExternalInterface,
    stream_url : Arc<Mutex<Option<String>>>,
}

impl Drop for FfmpegHandler
{
    fn drop(&mut self) {
        let rtsp_client = self.rtsp_client.clone();
        let frame_grabber = self.frame_grabber.clone();
        let mp4_recorder = self.mp4_recorder.clone();
        let hls_server = self.hls_server.clone();
        let handle = tokio::runtime::Handle::current().spawn_blocking(move || 
        {
            let _ = rtsp_client.blocking_lock().take();
            let _ = frame_grabber.blocking_lock().take();
            let _ = mp4_recorder.blocking_lock().take();
            let _ = hls_server.blocking_lock().take();
        });
        while !handle.is_finished(){}
    }
}

impl FfmpegHandler
{
    pub fn new() -> FfmpegHandler
    {
        let (rtsp_client_ex, rtsp_client_in) = FfmpegProcessInterface ::new(100,100);
        let (frame_grabber_ex, frame_grabber_in) = FfmpegProcessInterface ::new(100,5);
        let (mp4_recorder_ex, mp4_recorder_in) = FfmpegProcessInterface ::new(100,100);
        let (hls_server_ex, hls_server_in) = FfmpegProcessInterface ::new(100,100);
        let stream_url = Arc::new(Mutex::new(None));

        let rtsp_client = FfmpegProcess::new(
            ffmpeg_process::FfmpegProcessType::RtspClient, rtsp_client_in, stream_url.clone(), false);
        let frame_grabber = FfmpegProcess::new(
            ffmpeg_process::FfmpegProcessType::FramesGrabber, frame_grabber_in, stream_url.clone(), false);
        let mp4_recorder = FfmpegProcess::new(
            ffmpeg_process::FfmpegProcessType::Mp4Recorder, mp4_recorder_in, stream_url.clone(), true);
        let hls_server = FfmpegProcess::new(
            ffmpeg_process::FfmpegProcessType::HlsServer, hls_server_in, stream_url.clone(), false);

        let mut rtsp_output_receiver = rtsp_client_ex.output_data_receiver.resubscribe();
        let hls_server_input_sender = hls_server_ex.input_data_sender.clone();
        let frame_grabber_input_sender = frame_grabber_ex.input_data_sender.clone();
        let mp4_recorder_input_sender = mp4_recorder_ex.input_data_sender.clone();

        // Stops when FfmpegHandler is destroyed -> all ffmpeg processes are destroyed -> rtsp_output_receiver has no senders left
        tokio::spawn(async move 
        {
            loop 
            {
                match rtsp_output_receiver.recv().await
                {
                    Ok((data, None)) => 
                    {
                        hls_server_input_sender.send(data.clone()).unwrap();
                        frame_grabber_input_sender.send(data.clone()).unwrap();
                        mp4_recorder_input_sender.send(data.clone()).unwrap();
                    }
                    Err(broadcast::error::RecvError::Closed) => {return;}
                    Err(broadcast::error::RecvError::Lagged(_)) => {}
                    _ => {},
                }
            }
        });

        FfmpegHandler
        {
            rtsp_client,
            hls_server,
            frame_grabber,
            mp4_recorder,
            rtsp_client_interface : rtsp_client_ex,
            hls_server_interface : hls_server_ex,
            frame_grabber_interface : frame_grabber_ex,
            mp4_recorder_interface : mp4_recorder_ex,
            stream_url,
        }
    }

    pub fn get_frames_receiver(&self) -> tokio::sync::broadcast::Receiver<(Vec<u8>, Option<Resolution>)>
    {
        self.frame_grabber_interface.output_data_receiver.resubscribe()
    }

    pub async fn get_stream_url(&self) -> Option<String>
    {
        return self.stream_url.lock().await.clone();
    }

    pub async fn set_camera_config(&mut self, config : CameraConfig)
    {
        // Send active flags and camera_config to all the ffmpeg processes
        self.rtsp_client_interface.active_sender.send(true).unwrap();
        self.hls_server_interface.active_sender.send(true).unwrap();
        self.mp4_recorder_interface.active_sender.send(true).unwrap();
        self.frame_grabber_interface.active_sender.send(true).unwrap();

        self.rtsp_client_interface.camera_config_sender.send(config.clone()).unwrap();
        self.hls_server_interface.camera_config_sender.send(config.clone()).unwrap();
        self.mp4_recorder_interface.camera_config_sender.send(config.clone()).unwrap();
        self.frame_grabber_interface.camera_config_sender.send(config.clone()).unwrap();
    }
}