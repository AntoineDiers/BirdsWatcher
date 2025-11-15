use chrono::Weekday;
use serde::{Serialize, Deserialize};
use uuid::Uuid;

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct TimePeriod
{
    pub start_hours : i32,
    pub start_minutes : i32,
    pub end_hours : i32,
    pub end_minutes : i32,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum DaysOfWeek
{
    Lundi,
    Mardi,
    Mercredi,
    Jeudi,
    Vendredi,
    Samedi,
    Dimanche,
}

impl DaysOfWeek
{
    pub fn from_chrono_weekday(weekday : Weekday) -> DaysOfWeek
    {
        match weekday 
        {
            Weekday::Mon => Self::Lundi,
            Weekday::Tue => Self::Mardi,  
            Weekday::Wed => Self::Mercredi,  
            Weekday::Thu => Self::Jeudi,  
            Weekday::Fri => Self::Vendredi,  
            Weekday::Sat => Self::Samedi,  
            Weekday::Sun => Self::Dimanche,    
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct DaySchedule
{
    pub day : DaysOfWeek,
    pub schedule : Vec<TimePeriod>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct Schedule
{
    pub days : Vec<DaySchedule>,
}

impl Schedule
{
    pub fn new() -> Schedule
    {
        Schedule
        {
            days : 
            [
                DaySchedule {day : DaysOfWeek::Lundi, schedule : vec![]},
                DaySchedule {day : DaysOfWeek::Mardi, schedule : vec![]},
                DaySchedule {day : DaysOfWeek::Mercredi, schedule : vec![]},
                DaySchedule {day : DaysOfWeek::Jeudi, schedule : vec![]},
                DaySchedule {day : DaysOfWeek::Vendredi, schedule : vec![]},
                DaySchedule {day : DaysOfWeek::Samedi, schedule : vec![]},
                DaySchedule {day : DaysOfWeek::Dimanche, schedule : vec![]},
            ].to_vec()
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum CameraResolution
{
    _1920x1080,
    _1280x720,
    _720x480,
    _640x360,
}

impl CameraResolution
{
    pub fn get_size(&self) -> (u32, u32)
    {
        match self 
        {
            CameraResolution::_1920x1080 => (1920,1080),
            CameraResolution::_1280x720 => (1280,720),
            CameraResolution::_720x480 => (720,480),
            CameraResolution::_640x360 => (640,360),    
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct MovementDetectionConfig
{
    pub threshold : f64,
    pub duration_min : f64,
    pub duration_max : f64,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct CameraConfig
{
    pub id : String,
    pub name : String,
    pub ip : Option<String>,
    pub username : Option<String>,
    pub password : Option<String>,
    pub data_folder : Option<String>,
    pub schedule : Schedule,
    pub resolution : CameraResolution,
    pub detection_threshold : f64,
    pub clips_duration : u32,
}

impl CameraConfig
{
    pub fn new() -> CameraConfig
    {
        CameraConfig
        {
            id : Uuid::new_v4().to_string(),
            name : "Caméra Sans Nom".to_string(),
            username : None,
            password : None,
            ip : None,
            data_folder : None,
            schedule : Schedule::new(),
            resolution : CameraResolution::_1920x1080,
            detection_threshold : 50.,
            clips_duration : 30,
        }
    }
}
