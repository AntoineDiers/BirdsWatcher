import { Component, OnInit, ChangeDetectionStrategy, inject, ViewEncapsulation, ChangeDetectorRef } from '@angular/core';
import { BackendSubscriberService } from '../backend-subscriber.service';
import { emit } from '@tauri-apps/api/event';
import { CommonModule } from '@angular/common';
import { ButtonModule } from 'primeng/button';


@Component({
    selector: 'live-menu',
    standalone: true,
    templateUrl: './live-menu.component.html',
    styleUrl: './live-menu.component.css',
    changeDetection: ChangeDetectionStrategy.Default,
    encapsulation: ViewEncapsulation.None,
    imports: [
        CommonModule,
        ButtonModule]
})

export class LiveMenu implements OnInit{

    private change_detector = inject(ChangeDetectorRef)
    backendSubscriber = inject(BackendSubscriberService);

    ngOnInit(): void {
        this.backendSubscriber.backendStateSubject.subscribe((value) => {
            this.change_detector.detectChanges();
        });
    }

    manualRecordingOn()
    {
        return this.backendSubscriber.currentCamera?.is_recording_manual;
    }

    onStartRecording(_ : MouseEvent)
    {
        emit("frontend_event",{'type' : 'StartRecording'});
    }

    onStopRecording(_ : MouseEvent)
    {
        emit("frontend_event",{'type' : 'StopRecording'});
    }

    onSaveScreenshot(_ : MouseEvent)
    {
        emit("frontend_event",{'type' : 'SaveScreenshot'});
    }
}
