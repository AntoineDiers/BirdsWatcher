import { Injectable } from '@angular/core';
import { Subject } from 'rxjs';
import { listen } from '@tauri-apps/api/event';
import { BackendEvent, BackendEvents } from '../interfaces/backend_event';
import { CameraState } from '../interfaces/camera_state';
import { BackendState } from '../interfaces/backend_state';

@Injectable({
providedIn: 'root'
})
export class BackendSubscriberService {

    public backendStateSubject = new Subject<BackendState>();
    public backendState? : BackendState;
    public currentCamera? : CameraState;
    public movemenDetectionScore = 0;
    constructor() { 
        listen('backend_event', (event) => {
            console.log(event);
            let e = event.payload as BackendEvent;
            if(e.type == BackendEvents[BackendEvents.SendState]){
                this.backendState = e.content.app_state as BackendState;
                this.backendState?.cameras.forEach((cam) =>{
                    if(cam.config.id == this.backendState?.selected_camera){
                        this.currentCamera = cam;
                    }
                });
                this.backendStateSubject.next(e.content.app_state as BackendState);
            }
        })
    }
}