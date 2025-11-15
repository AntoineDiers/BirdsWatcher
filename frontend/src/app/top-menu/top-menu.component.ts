import { Component, OnInit, ChangeDetectionStrategy, inject, Input, ViewEncapsulation, ChangeDetectorRef } from '@angular/core';
import { emit, listen } from '@tauri-apps/api/event';
import { BackendEvent, BackendEvents } from '../../interfaces/backend_event';
import { BackendState, SelectedMenu } from '../../interfaces/backend_state';
import { DropdownModule, DropdownChangeEvent } from 'primeng/dropdown';
import { StyleClassModule } from 'primeng/styleclass';
import { ButtonModule } from 'primeng/button';
import { SelectButtonModule } from 'primeng/selectbutton';
import { SelectItem, SelectItemGroup } from 'primeng/api';
import { CommonModule } from '@angular/common';
import { FormControl, FormGroup, FormsModule, ReactiveFormsModule } from '@angular/forms';
import { BackendSubscriberService } from '../backend-subscriber.service';

@Component({
    selector: 'top-menu',
    standalone: true,
    templateUrl: './top-menu.component.html',
    styleUrl: './top-menu.component.css',
    changeDetection: ChangeDetectionStrategy.Default,
    encapsulation: ViewEncapsulation.None,
    imports: [
        FormsModule,
        DropdownModule,
        StyleClassModule,
        ButtonModule,
        SelectButtonModule,
        CommonModule,
        ReactiveFormsModule]
})

export class TopMenuComponent implements OnInit {

    change_detector = inject(ChangeDetectorRef);
    backendSubscriber = inject(BackendSubscriberService);

    topMenuFormGroup = new FormGroup({
        selectedCamera: new FormControl()
    });

    ngOnInit(): void {
        this.backendSubscriber.backendStateSubject.subscribe((value) => {
            this.topMenuFormGroup.controls.selectedCamera.setValue({value: this.backendSubscriber.currentCamera});
            this.change_detector.detectChanges();
        });
    }

    // -------------------------
    // Mode selector
    // -------------------------

    onSelectSettings(event : MouseEvent)
    {
        emit("frontend_event",{'type' : 'SelectMenu', 'content' : {'menu' : SelectedMenu.Settings}});
    }
    onSelectLivestream(event : MouseEvent)
    {
        emit("frontend_event",{'type' : 'SelectMenu', 'content' : {'menu' : SelectedMenu.Live}});
    }
    onSelectRecordings(event : MouseEvent)
    {
        emit("frontend_event",{'type' : 'SelectMenu', 'content' : {'menu' : SelectedMenu.Files}});
    }
    
    // -------------------------
    // Camera selector
    // -------------------------

    getCamerasList(): SelectItemGroup[]
    {

        let group : SelectItemGroup = {
            label : '',
            items : []
        }
        this.backendSubscriber.backendState?.cameras.forEach((cam) => {
            group.items.push({
                    label : cam.config.name,
                    value : cam,
                }
            )
        })

        let addCameraGroup : SelectItemGroup = {
            label : 'add_camera_field',
            items : []
        } 
        
        return [group, addCameraGroup];
    }

    onSelectCamera(event : DropdownChangeEvent)
    {
        emit("frontend_event",{'type' : 'SelectCamera', 'content' : {'camera_id' : event.value.value.config.id}})
    }

    onAddCamera(event : MouseEvent)
    {
        emit("frontend_event",{'type' : 'AddCamera'});
    }

    onRemoveCamera(event : MouseEvent, camera_id: string)
    {
        emit("frontend_event",{'type' : 'RemoveCamera', 'content' : {'camera_id' : camera_id}})
    }

    // Camera state icon
    getCameraState()
    {
        if(!this.backendSubscriber.currentCamera?.is_connected)
        {
            return 'disconnected';
        }
        if(this.backendSubscriber.currentCamera?.is_recording)
        {
            return 'recording';
        }
        return 'connected';
    }
    
}
