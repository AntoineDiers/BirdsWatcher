use std::{io::Write, process::ChildStdin};
use std::sync::Arc;
use anyhow::{Error, Result};
use ffmpeg_sidecar::event::FfmpegEvent;
use ffmpeg_sidecar::iter::FfmpegIterator;
use tokio::sync::Mutex;
use tokio::sync::broadcast;
use ffmpeg_sidecar::child::FfmpegChild;
use crate::camera::camera_config::CameraConfig;
use crate::camera::ffmpeg::ffmpeg_process_interface::Resolution;

use super::ffmpeg_process_interface::FfmpegProcessInternalInterface;
use super::frame_grabber::spawn_frame_grabber;
use super::hls_server::spawn_hls_server;
use super::mp4_recorder::spawn_mp4_recorder;
use super::rtsp_client::spawn_rtsp_client;

pub enum FfmpegProcessType
{
    RtspClient,
    HlsServer,
    Mp4Recorder,
    FramesGrabber,
}

pub struct FfmpegProcess
{ 
    process_type : FfmpegProcessType,
    process : Option<(FfmpegChild, ChildStdin)>,
    interface : FfmpegProcessInternalInterface,
    camera_config : Option<CameraConfig>,
    active : bool,
    stream_url : Arc<Mutex<Option<String>>>,
    exit_cleanly : bool,
}

impl Drop for FfmpegProcess
{
    fn drop(&mut self) {
        self.stop();
    }
}

impl FfmpegProcess
{
    pub fn new (
        process_type : FfmpegProcessType,
        interface : FfmpegProcessInternalInterface,
        stream_url : Arc<Mutex<Option<String>>>,
        exit_cleanly : bool) -> Arc<Mutex<Option<FfmpegProcess>>>
    {
        let ffmpeg_process = Arc::new(Mutex::new(Some(FfmpegProcess
        {
            process_type,
            process : None,
            interface,
            camera_config : None,
            active : false,
            stream_url,
            exit_cleanly
        })));

        let ffmpeg_process_clone = ffmpeg_process.clone(); 
        // Task ends when interface is dropped
        tokio::task::spawn(async move
        {
            let mut input_data_receiver = ffmpeg_process_clone.lock().await.as_ref().unwrap().interface.input_data_receiver.resubscribe();
            let mut camera_config_receiver = ffmpeg_process_clone.lock().await.as_ref().unwrap().interface.camera_config_receiver.resubscribe();
            let mut active_receiver = ffmpeg_process_clone.lock().await.as_ref().unwrap().interface.active_receiver.resubscribe();
            
            loop 
            {
                tokio::select! 
                {
                    data = input_data_receiver.recv() =>
                    {
                        match data
                        {
                            Ok(d) => {
                                match ffmpeg_process_clone.lock().await.as_mut()
                                {
                                    Some(p) => {p.on_data(d)},
                                    None => {break;},
                                }
                            },
                            Err(broadcast::error::RecvError::Lagged(_)) => {},
                            Err(broadcast::error::RecvError::Closed) => { break; }
                        }
                    }
                    camera_config = camera_config_receiver.recv() => 
                    {
                        match camera_config
                        {
                            Ok(conf) => {
                                match ffmpeg_process_clone.lock().await.as_mut()
                                {
                                    Some(p) => {p.on_camera_config(conf).await},
                                    None => {break;},
                                }
                            },
                            Err(broadcast::error::RecvError::Lagged(_)) => {},
                            Err(broadcast::error::RecvError::Closed) => { break; }
                        }
                    }
                    active = active_receiver.recv() =>
                    {
                        match active
                        {
                            Ok(a) => {
                                match ffmpeg_process_clone.lock().await.as_mut()
                                {
                                    Some(p) => {p.on_set_active(a).await},
                                    None => {break;},
                                }
                            },
                            Err(broadcast::error::RecvError::Lagged(_)) => {},
                            Err(broadcast::error::RecvError::Closed) => { break; }
                        }
                    }
                }
            }
        });  
        ffmpeg_process
    }

    async fn on_set_active(&mut self, active : bool)
    {
        self.active = active;
        match (active, self.is_running())
        {
            (true, false) => {
                let _ = self.start().await;},
            (false, true) => {
                self.stop();
            },
            _ => {}
        }
    }

    async fn on_camera_config(&mut self, camera_config : CameraConfig)
    {
        if self.camera_config != Some(camera_config.clone())
        {
            self.camera_config = Some(camera_config);
            self.stop();
            if self.active
            {
                let _ = self.start().await;
            }
        }
    }

    fn on_data(&mut self, data : Vec<u8>)
    {
        if let Some((_, stdin)) = &mut self.process
        {
            if stdin.write_all(&data).is_err()
            {
                self.stop();
            }
        }
    }

    fn is_running(&mut self) -> bool
    {
        let mut res = false;
        if let Some((process, _)) = &mut self.process
        {
            match process.as_inner_mut().try_wait()
            {
                Ok(None) => {res = true;}
                _ => {}
            }
        }
        res
    }

    fn stop(&mut self)
    {
        if let Some((mut process, _)) = self.process.take()
        {
            match self.exit_cleanly
            {
                true => {let _ = process.quit();},
                false => {let _ = process.kill();}
            }  
        }
    }

    async fn init_child(&mut self) -> Result<FfmpegIterator>
    {
        let cam_config = self.camera_config.clone().ok_or(Error::msg("Camera config not received"))?;
        let mut child = match self.process_type
        {
            FfmpegProcessType::RtspClient => { spawn_rtsp_client(cam_config)? },
            FfmpegProcessType::FramesGrabber => { spawn_frame_grabber(cam_config)? },
            FfmpegProcessType::Mp4Recorder => { spawn_mp4_recorder(cam_config).await? },
            FfmpegProcessType::HlsServer => { spawn_hls_server(cam_config, self.stream_url.clone()).await? }
        };
        match (child.take_stdin(), FfmpegIterator::new(&mut child))
        {
            (Some(stdin), Ok(iterator)) => 
            {
                self.process = Some((child, stdin));
                Ok(iterator)
            },
            _ => 
            {
                let _ = child.kill();
                Err(Error::msg("Failed to get stdin and iterator from child"))
            }
        }
    }

    async fn start(&mut self) -> Result<()>
    {
        let output_iterator = self.init_child().await?;
        let output_data_sender = self.interface.output_data_sender.clone();
        std::thread::spawn(move || 
        {
            output_iterator.for_each(|event|
            {
                if let FfmpegEvent::OutputFrame(frame) = &event
                {
                    if output_data_sender.send((frame.data.clone(), Some(Resolution { width: frame.width, height: frame.height }))).is_err()
                    {
                        return;
                    }
                }

                if let FfmpegEvent::OutputChunk(chunk) = &event
                {
                    if output_data_sender.send((chunk.clone(), None)).is_err()
                    {
                        return;
                    }
                }
                
            });
        });
        Ok(())
    }

    

}