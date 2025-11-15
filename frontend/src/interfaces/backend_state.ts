import {CameraState} from './camera_state';

export enum SelectedMenu {
    Settings = 'Settings',
    Live = 'Live',
    Files = 'Files',
}

export interface BackendState
{
    cameras : CameraState[],
    selected_camera? : string,
    selected_menu : SelectedMenu,
}