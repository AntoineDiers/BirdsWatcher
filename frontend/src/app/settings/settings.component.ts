import { Component, OnInit, ChangeDetectionStrategy, inject, Input, ViewEncapsulation, ChangeDetectorRef } from '@angular/core';
import { FormControl, FormGroup, FormsModule, ReactiveFormsModule } from '@angular/forms';
import { BackendSubscriberService } from '../backend-subscriber.service';
import { InputTextModule } from 'primeng/inputtext';
import { emit } from '@tauri-apps/api/event';
import { ButtonModule } from 'primeng/button';
import { FloatLabelModule } from 'primeng/floatlabel';
import { open } from '@tauri-apps/api/dialog';
import { DayOfWeek, Schedule, DaySchedule, TimePeriod, Resolution } from '../../interfaces/camera_state';
import { CommonModule } from '@angular/common';
import { CalendarModule } from 'primeng/calendar';
import { DropdownModule, DropdownChangeEvent } from 'primeng/dropdown';
import { SliderModule } from 'primeng/slider';

export interface FrontendDaySchedule
{
    day : DayOfWeek
    schedule : FormGroup[]
}

@Component({
    selector: 'settings',
    standalone: true,
    templateUrl: './settings.component.html',
    styleUrl: './settings.component.css',
    changeDetection: ChangeDetectionStrategy.Default,
    encapsulation: ViewEncapsulation.None,
    imports: [
        FormsModule, 
        ReactiveFormsModule, 
        InputTextModule, 
        ButtonModule,
        FloatLabelModule,
        CommonModule,
        CalendarModule,
        DropdownModule,
        SliderModule]
})

export class Settings implements OnInit{

    private change_detector = inject(ChangeDetectorRef)
    private backendSubscriber = inject(BackendSubscriberService);
    private lastSelectedCamera? = "";
    availableResolutions : string[] = [
        Resolution[Resolution._1920x1080], 
        Resolution[Resolution._1280x720], 
        Resolution[Resolution._720x480], 
        Resolution[Resolution._640x360]]

    formGroup = new FormGroup({
        cameraName: new FormControl(),
        cameraIp: new FormControl(),
        cameraFolder: new FormControl(),
        cameraUsername : new FormControl(),
        cameraPassword : new FormControl(),
        cameraResolution : new FormControl(),
        cameraDetectionThreshold : new FormControl(),
        cameraDetectionScore : new FormControl(),
        cameraClipDuration : new FormControl(),
    });

    scheduleForm : FrontendDaySchedule[]= [];

    ngOnInit(): void {
        this.backendSubscriber.backendStateSubject.subscribe((value) => {
            if (this.backendSubscriber.backendState?.selected_camera != this.lastSelectedCamera)
            {
                this.reloadSettingsValues();
                this.reloadScheduleValues();
                this.lastSelectedCamera = this.backendSubscriber.backendState?.selected_camera;
            }
            this.formGroup.controls.cameraDetectionScore.setValue(this.backendSubscriber.currentCamera?.movement_detection_score);
            this.change_detector.detectChanges();
        });

        this.reloadSettingsValues();
        this.reloadScheduleValues();
        this.change_detector.detectChanges();
    }

    updateDisplay()
    {
        this.change_detector.detectChanges();
    }

    reloadSettingsValues()
    {
        this.formGroup.setValue({
            cameraName : this.backendSubscriber.currentCamera?.config.name,
            cameraIp : this.backendSubscriber.currentCamera?.config.ip,
            cameraFolder : this.backendSubscriber.currentCamera?.config.data_folder,
            cameraUsername : this.backendSubscriber.currentCamera?.config.username,
            cameraPassword : this.backendSubscriber.currentCamera?.config.password,
            cameraResolution : Resolution[this.backendSubscriber.currentCamera?.config.resolution!],
            cameraDetectionThreshold : this.backendSubscriber.currentCamera?.config.detection_threshold,
            cameraDetectionScore : this.backendSubscriber.currentCamera?.movement_detection_score,
            cameraClipDuration : this.backendSubscriber.currentCamera?.config.clips_duration,
        })
    }

    reloadScheduleValues()
    {
        this.scheduleForm = [];
        this.backendSubscriber.currentCamera?.config.schedule.days.forEach((daySchedule) =>
        {
            
            let frontendDaySchedule : FrontendDaySchedule = {
                day : daySchedule.day,
                schedule : [],
            }

            daySchedule.schedule.forEach((timePeriod) =>
            {
                let formGroup = new FormGroup({
                    start: new FormControl(),
                    end: new FormControl(),
                });

                formGroup.setValue({
                    start : timePeriod.start_hours + ':' + timePeriod.start_minutes,
                    end : timePeriod.end_hours + ':' + timePeriod.end_minutes,
                }
                );
                
                frontendDaySchedule.schedule.push(formGroup);
            })

            this.scheduleForm.push(frontendDaySchedule);
        });
    }

    async onChoseFolder(event : MouseEvent){
        const selected = await open({
            directory: true,
            multiple: false,
        });
        if(selected != null)
        {
            this.formGroup.controls.cameraFolder.setValue(selected);
        }
    }

    onAddTimePeriod(day : string){
        this.scheduleForm.forEach((daySchedule) => {
            if(daySchedule.day == day)
            {
                let formGroup = new FormGroup({
                    start: new FormControl(),
                    end: new FormControl(),
                });
                
                daySchedule.schedule.push(formGroup);
            }
        });
        this.change_detector.detectChanges();
    }

    onRemoveTimePeriod(day : string, index : number)
    {
        this.scheduleForm.forEach((daySchedule) => {
            if(daySchedule.day == day)
            {
                daySchedule.schedule.splice(index,1);
            }
        });
        this.change_detector.detectChanges();
    }

    onSave(event : MouseEvent){

        // Settings
        let cam = this.backendSubscriber.currentCamera?.config;
        if(cam == undefined) {return;}
        cam.name = this.formGroup.controls.cameraName.value;
        cam.ip = this.formGroup.controls.cameraIp.value;
        cam.data_folder = this.formGroup.controls.cameraFolder.value;
        cam.username = this.formGroup.controls.cameraUsername.value;
        cam.password = this.formGroup.controls.cameraPassword.value;
        cam.resolution = this.formGroup.controls.cameraResolution.value;
        cam.detection_threshold = this.formGroup.controls.cameraDetectionThreshold.value;
        cam.clips_duration = this.formGroup.controls.cameraClipDuration.value;
        
        let schedule : Schedule =
        {
            days : []
        }
        this.scheduleForm.forEach(element => 
        {
            let day : DaySchedule = 
            {
                day : element.day,
                schedule : []
            }

            element.schedule.forEach(timePeriod =>{
                let start : Date = timePeriod.controls['start'].value;
                let end : Date = timePeriod.controls['end'].value;
                let period : TimePeriod = {
                    start_hours : start.getHours(),
                    start_minutes : start.getMinutes(),
                    end_hours : end.getHours(),
                    end_minutes : end.getMinutes(),
                };
                day.schedule.push(period);
            })

            schedule.days.push(day);

        });
        cam.schedule = schedule;

        console.log(cam);
        
        emit("frontend_event",{'type' : 'EditCamera', 'content' : {'camera_config' : cam}});
    }

    onSelectResolution(event : DropdownChangeEvent)
    {
        this.formGroup.controls.cameraResolution.setValue(event.value);
    }

    onCancel(event : MouseEvent){
        this.reloadSettingsValues();
        this.reloadScheduleValues();
        this.change_detector.detectChanges();
    }
    
}
