use std::time::{SystemTime, UNIX_EPOCH};
use serde::{Serialize, Deserialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum ErrorSource
{
    Global,
    Camera{ name : String }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AppError
{
    source : ErrorSource,
    stamp : f64,
    message : String
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ErrorsHandler
{
    errors : Vec<AppError>,
    buffer_size : i32,
}

impl ErrorsHandler
{
    pub fn new() -> ErrorsHandler
    {
        ErrorsHandler { errors: vec![], buffer_size : 100 }
    }

    pub fn on_error(&mut self, source : ErrorSource, message : String)
    {
        let error = AppError{
            source,
            message,
            stamp : SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs_f64()
        };
        println!("⚠ ERROR : {:?}", error);
        self.errors.push(error);
        
    }
}