use crate::errors_handler::ErrorsHandler;
use crate::errors_handler::ErrorSource;
use chrono::DateTime;
use chrono::Local;
use chrono::{Datelike, Timelike};

use rayon::prelude::*;
use image::{ImageBuffer, Rgb, RgbImage};
use tokio::sync::broadcast::Receiver;
use std::ffi::OsStr;
use std::io::BufReader;
use std::{path::PathBuf, str::FromStr, sync::Arc, time::{SystemTime, UNIX_EPOCH}};
use anyhow::{Result, Error};
use image::imageops::resize;
use tokio::sync::broadcast::error::RecvError;
use tokio::sync::Mutex;

use super::camera_config::DaysOfWeek;
use super::camera_config::TimePeriod;
use super::{camera_config::CameraConfig, ffmpeg::ffmpeg_process_interface::Resolution};

enum RecordingBufferEntry
{
    Ready{start_stamp : f64, end_stamp : f64},
    Pending
}

pub struct MovementDetector
{
    record_stamps : Vec<f64>,
    movement_detection_score : f64,
    camera_config : CameraConfig,
    previous_frame : Option<(f64, RgbImage)>,
    previous_frame_resized : Option<(f64, RgbImage)>,
    image_time_to_live : f64,
}

impl MovementDetector
{
    pub fn new(mut frames_receiver : Receiver<(Vec<u8>, Option<Resolution>)>, 
    camera_config : CameraConfig,
    errors_handler : Arc<Mutex<ErrorsHandler>>) -> Arc<Mutex<MovementDetector>>
    {
        let res = Arc::new(Mutex::new(MovementDetector
        {
            record_stamps : vec![],
            movement_detection_score : 0.,
            previous_frame : None,
            previous_frame_resized : None,
            camera_config,
            image_time_to_live : 2.
        }));

        let detector = res.clone();
        tokio::spawn(async move
        {
            loop 
            {
                match frames_receiver.recv().await
                {
                    Ok((buf, optionnal_resolution)) => 
                    {
                        let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs_f64();
                        if let Some(resolution) = optionnal_resolution
                        {
                            let image_buffer : Option<ImageBuffer<Rgb<u8>, Vec<u8>>> = ImageBuffer::from_raw(resolution.width, resolution.height, buf);
                            if let Some(img) = image_buffer
                            {
                                let image_resized = resize(&img, 640, 360, image::imageops::FilterType::Nearest);
                                let previous = detector.lock().await.previous_frame_resized.clone();
                                
                                if let Some((previous_stamp, previous_frame)) = previous
                                {
                                    let ttl = detector.lock().await.image_time_to_live.clone();
                                    if now - previous_stamp < ttl
                                    {
                                        if let Ok(diff) = MovementDetector::compare_images(&previous_frame, &image_resized)
                                        {
                                            let current_detection_score = detector.lock().await.movement_detection_score;
                                            detector.lock().await.movement_detection_score = f64::max(current_detection_score, diff * 100.);

                                            let threshold = detector.lock().await.camera_config.detection_threshold.clone() / 100.;
                                            if diff >= threshold && detector.lock().await.is_autorecord_enabled()
                                            {
                                                detector.lock().await.record_stamps.push(now);
                                            }
                                        }
                                    }
                                }
                                detector.lock().await.previous_frame = Some((now, img));
                                detector.lock().await.previous_frame_resized = Some((now, image_resized));
                            }
                        }
                    },
                    Err(RecvError::Lagged(_)) => {},
                    Err(RecvError::Closed) => 
                    {
                        errors_handler.lock().await.on_error(ErrorSource::Global, 
                            "Movement detection channel unexpectedly closed".to_string());
                    }
                }
            }
        });

        res
    }

    fn is_autorecord_enabled(&self) -> bool
    {
        let now = Local::now();
        let day = DaysOfWeek::from_chrono_weekday(now.weekday());
        for day_schedule in &self.camera_config.schedule.days
        {
            if day_schedule.day == day
            {
                for time_period in &day_schedule.schedule
                {
                    if self.is_in_time_period(&now, time_period)
                    {
                        return true;
                    }
                }
            }
        }

        false
    }

    fn is_in_time_period(&self, time : &DateTime<Local>, period : &TimePeriod) -> bool
    {
        let start = period.start_hours * 60 + period.start_minutes;
        let end = period.end_hours * 60 + period.end_minutes;
        let now = (time.hour() * 60 + time.minute()) as i32;
        start <= now && now <= end
    }

    pub fn get_movement_detection_score(&mut self) -> f64
    {
        let res = self.movement_detection_score;
        self.movement_detection_score = 0.;
        res
    }

    pub fn set_config(&mut self, config : CameraConfig)
    {
        self.camera_config = config;
    }

    pub fn is_receiving_data(&self) -> bool
    {
        let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs_f64();
        match self.previous_frame 
        {
            Some((s,_)) if now - s < self.image_time_to_live => true,
            _ => false
        }
    }

    pub fn is_recording(&self) -> bool
    {
        let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs_f64();
        match self.record_stamps.last() 
        {
            Some(s) if now - s < self.image_time_to_live => true,
            _ => false
        }
    }

    pub fn get_last_frame(&self) -> Option<RgbImage>
    {
        let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs_f64();
        match &self.previous_frame
        {
            Some((s,f))  => 
            {
                if now - s < self.image_time_to_live
                {
                    Some(f.clone())
                }
                else {
                    None
                }
                
            },
            _ => None
        }
    }

    fn get_data_folder(&self) -> Result<PathBuf>
    {
        let s = self.camera_config.data_folder.clone().ok_or(Error::msg("Data Folder not set"))?;
        let res = PathBuf::from_str(&s)?;
        Ok(res)
    }

    async fn process_recording_buffer_entry(&mut self, filepath : PathBuf) -> Result<RecordingBufferEntry>
    {
        if filepath.extension().unwrap_or(OsStr::new("")).to_str() != Some("mp4")
        {
            return Err(Error::msg("File is not a mp4"));
        }

        let metadata = tokio::fs::metadata(filepath.clone()).await?;
        let start_stamp = metadata.created()?.duration_since(UNIX_EPOCH)?.as_secs_f64();
        let modified_stamp = metadata.modified()?.duration_since(UNIX_EPOCH)?.as_secs_f64();
        let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs_f64();

        if now - modified_stamp < 5.
        {
            return Ok(RecordingBufferEntry::Pending);
        }

        let f = std::fs::File::open(filepath)?;
        let mp4 = mp4::Mp4Reader::read_header(BufReader::new(f), metadata.len())?;

        Ok(RecordingBufferEntry::Ready { 
            start_stamp, 
            end_stamp: start_stamp + mp4.duration().as_secs_f64() })
    }

    pub fn keep_recording(&self, start_stamp : f64, end_stamp : f64) -> bool
    {
        for stamp in  &self.record_stamps
        {
            if *stamp > start_stamp && *stamp < end_stamp
            {
                return true;
            }
        }
        false
    }

    pub async fn move_recording(&self, filepath : PathBuf, start_stamp : f64) -> Result<()>
    {
        let data_folder = self.get_data_folder()?;
        let datetime = DateTime::from_timestamp(start_stamp as i64, 0).ok_or(Error::msg(""))?;
        let filename = format!("{:02}-{:02}-{:02}_{:02}h{:02}m{:02}s.mp4", 
        datetime.day(), datetime.month(), datetime.year(), datetime.hour(), datetime.minute(), datetime.second());
        
        tokio::fs::rename(filepath, data_folder.join(filename)).await?;

        Ok(())
    }

    pub async fn update(&mut self, manual_recording_on : bool) -> Result<()>
    {
        let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs_f64();
        
        if manual_recording_on
        {
            self.record_stamps.push(now);
        }

        // Remove detections that are too old
        self.record_stamps.retain(|e|
        {
            *e > now - self.camera_config.clips_duration as f64
        });

        // Store or delete new clips
        let data_folder = self.get_data_folder()?;
        let buffer_folder = data_folder.join("recordings_buffer");
        let mut entries = tokio::fs::read_dir(buffer_folder).await?;

        while let Some(entry) = entries.next_entry().await?
        {
            match self.process_recording_buffer_entry(entry.path()).await
            {
                Ok(RecordingBufferEntry::Ready { start_stamp, end_stamp }) if self.keep_recording(start_stamp, end_stamp) => 
                {
                    let _ = self.move_recording(entry.path(), start_stamp).await;
                },
                Ok(RecordingBufferEntry::Pending) => {},
                _ => 
                {
                    let _ = tokio::fs::remove_file(entry.path()).await;
                }
            }
        }

        Ok(())
    }

    fn compare_images(a : &RgbImage, b : &RgbImage) -> Result<f64>
    {
        if a.width() != b.width() || a.height() != b.height()
        {
            return Err(Error::msg("Can not compare images that do not have the same size"));
        }

        let a_data = a.as_raw();
        let b_data = b.as_raw();
        let mut new_data : Vec<f64> = std::iter::repeat(0.).take(a_data.len()).collect();

        new_data.par_iter_mut().enumerate().for_each(|(i, e)|{
            *e = f64::abs(a_data[i] as f64 - b_data[i] as f64) / 255.;
        });

        let sum : f64 = new_data.par_iter().sum();

        Ok(f64::sqrt(sum / new_data.len() as f64))
    }
}