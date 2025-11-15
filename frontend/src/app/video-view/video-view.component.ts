import { Component, OnInit, ChangeDetectionStrategy, inject, Input, ViewEncapsulation, ChangeDetectorRef } from '@angular/core';
import { FormControl, FormGroup, FormsModule, ReactiveFormsModule } from '@angular/forms';
import { BackendSubscriberService } from '../backend-subscriber.service';
import { InputTextModule } from 'primeng/inputtext';
import { emit } from '@tauri-apps/api/event';
import { ButtonModule } from 'primeng/button';
import { FloatLabelModule } from 'primeng/floatlabel';
import { open } from '@tauri-apps/api/dialog';
import { DayOfWeek, Schedule, DaySchedule, TimePeriod } from '../../interfaces/camera_state';
import { CommonModule } from '@angular/common';
import { CalendarModule } from 'primeng/calendar';
import { convertFileSrc } from '@tauri-apps/api/tauri';
import Hls from 'hls.js';
import { HlsListeners, Events } from 'hls.js';
import { SelectedMenu } from '../../interfaces/backend_state';
import {ViewChild, ElementRef} from '@angular/core';


@Component({
    selector: 'video-view',
    standalone: true,
    templateUrl: './video-view.component.html',
    styleUrl: './video-view.component.css',
    changeDetection: ChangeDetectionStrategy.Default,
    encapsulation: ViewEncapsulation.None,
    imports: [CommonModule]
})

export class VideoView implements OnInit{

    @ViewChild('streamElement', { static: false }) streamElement: ElementRef | undefined;

    videoSource? = "";
    replayMode = false;
    streamMode = false;
    private change_detector = inject(ChangeDetectorRef)
    private backendSubscriber = inject(BackendSubscriberService);
    hls = new Hls();

    ngOnInit(): void {

        this.hls.on(Events.ERROR, (event, data) => 
        {
            if(this.streamMode)
            {
                this.hls.loadSource(this.videoSource!);
            }
        });

        this.backendSubscriber.backendStateSubject.subscribe((value) => {
            if(this.backendSubscriber.backendState?.selected_menu == SelectedMenu.Files)
            {
                this.replayMode = true;
                this.streamMode = false;
                this.videoSource = convertFileSrc(this.backendSubscriber.currentCamera?.selected_recording!);
            }
            else
            {
                let newSource = convertFileSrc(this.backendSubscriber.currentCamera?.stream_url!);
                let streamModeChanged = this.streamMode != true;
                this.streamMode = true;
                this.replayMode = false;
                
                if(newSource != this.videoSource || streamModeChanged)
                {
                    this.change_detector.detectChanges();
                    this.videoSource = newSource;
                    let video = this.streamElement?.nativeElement as HTMLVideoElement;
                    this.hls.loadSource(this.videoSource);
                    this.hls.attachMedia(video);
                }
            }
            this.change_detector.detectChanges();
        });
    }
}
