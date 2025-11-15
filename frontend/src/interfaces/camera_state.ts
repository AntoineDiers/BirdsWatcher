export interface TimePeriod
{
    start_hours : number,
    start_minutes : number,
    end_hours : number,
    end_minutes : number,
}

export enum DayOfWeek
{
    Lundi = 'Lundi',
    Mardi = 'Mardi',
    Mercredi = 'Mercredi',
    Jeudi = 'Jeudi',
    Vendredi = 'Vendredi',
    Samedi = 'Samedi',
    Dimanche = 'Dimanche',
}


export interface DaySchedule
{
    day : DayOfWeek,
    schedule : TimePeriod[],
}

export interface Schedule
{
    days : DaySchedule[],
}

export enum Resolution
{
    _1920x1080 = '_1920x1080',
    _1280x720 = '_1280x720',
    _720x480 = '_720x480',
    _640x360 = '_640x360',
}

export interface MovementDetectionConfig
{
    threshold : number,
    duration_min : number,
    duration_max : number,
}

export interface CameraConfig
{
    id : string,
    name : string,
    username? : string,
    password? : string,
    ip? : string,
    data_folder? : string,
    schedule : Schedule,
    resolution : Resolution,
    detection_threshold : number,
    clips_duration : number,
}

export interface Recordings
{
    unarchived_recordings : Recording[],
    archived_recordings : Recording[],
}

export interface Recording{
    start_stamp : number,
    duration : number,
    filepath : string,
}

export interface CameraState
{
    config : CameraConfig,
    recordings : Recordings,
    stream_url? : string,
    selected_recording? : string,
    is_recording : boolean,
    is_recording_manual : boolean,
    is_connected : boolean,
    movement_detection_score : number,
}