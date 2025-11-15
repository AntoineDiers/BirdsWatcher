use serde::{Serialize, Deserialize};
use std::path::PathBuf;
use std::str::FromStr;
use anyhow::{Error, Result};
use std::time::UNIX_EPOCH;
use std::io::BufReader;
use std::ffi::OsStr;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Recording
{
    pub start_stamp : f64,
    pub duration : f64,
    pub filepath : String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RecordingsList
{
    pub unarchived_recordings : Vec<Recording>,
    pub archived_recordings : Vec<Recording>,
}

impl RecordingsList
{
    pub fn new() -> RecordingsList
    {
        RecordingsList{
            unarchived_recordings : vec![], 
            archived_recordings : vec![]}
    }

    pub async fn load(base_folder_string : &String) -> Result<RecordingsList>
    {
        let base_folder_path = PathBuf::from_str(base_folder_string)?;
        let mut archived_folder_path = base_folder_path.clone();
        archived_folder_path.push("archived");

        Ok(RecordingsList{
            unarchived_recordings : RecordingsList::scan_recording_folder(&base_folder_path).await?, 
            archived_recordings : RecordingsList::scan_recording_folder(&archived_folder_path).await?})
    }

    async fn scan_recording_folder(folder : &PathBuf) -> Result<Vec<Recording>> 
    {
        let mut res : Vec<Recording> = vec![];

        // Create the folder if it does not exist yet
        tokio::fs::create_dir_all(folder.clone()).await?;

        // Browse the folder
        let mut entries = tokio::fs::read_dir(folder).await?;

        while let Some(entry) = entries.next_entry().await?
        {
            // If the entry is a mp4 file
            if entry.path().extension().unwrap_or(OsStr::new("")).to_str() == Some("mp4")
            {
                // Parse its metadata to generate a Recording
                let pathbuf = entry.path();
                let path = pathbuf.as_os_str().to_str().ok_or(anyhow::Error::msg(""))?;
                let metadata = tokio::fs::metadata(entry.path()).await?;
                let creation_stamp = metadata.created()?;
                let start = creation_stamp.duration_since(UNIX_EPOCH)?;
                let f = std::fs::File::open(path)?;
                if let Ok(mp4) = mp4::Mp4Reader::read_header(BufReader::new(f), metadata.len())
                {
                    let recording = Recording{
                        filepath : path.to_string(),
                        start_stamp : start.as_secs_f64(),
                        duration : mp4.duration().as_secs_f64(),
                    };
                    res.push(recording);
                }
            }   
        }
        Ok(res)
    }

    pub async fn remove_unarchived_recordings(&mut self, from_stamp : f64, to_stamp : f64) -> Result<()>
    {
        let unarchived_recordings_clone = self.unarchived_recordings.clone();
        for recording in unarchived_recordings_clone
        {
            if recording.start_stamp > from_stamp && recording.start_stamp < to_stamp
            {
                trash::delete(recording.filepath)?;
            }
        }
        Ok(())
    }

    pub async fn move_recording(&mut self, filepath_string : String, base_folder_string : String, archive : bool) -> Result<()>
    {
        if self.unarchived_recordings.iter().any(|e|{return e.filepath == filepath_string})
        || self.archived_recordings.iter().any(|e|{return e.filepath == filepath_string})
        {
            let filepath = PathBuf::from_str(&filepath_string)?;
            let filename = filepath.file_name().ok_or(Error::msg("Failed to get filename"))?;
            let mut new_path = PathBuf::from_str(&base_folder_string)?;
            if archive
            {
                new_path.push("archived");
            }
            new_path.push(filename);
            tokio::fs::rename(filepath, new_path).await?;
        }
        Ok(())
    }
}