import { Component, OnInit, ChangeDetectionStrategy, inject, Input, ViewEncapsulation, ChangeDetectorRef } from '@angular/core';
import { FormControl, FormGroup, FormsModule, ReactiveFormsModule } from '@angular/forms';
import { BackendSubscriberService } from '../backend-subscriber.service';
import { InputTextModule } from 'primeng/inputtext';
import { emit } from '@tauri-apps/api/event';
import { ButtonModule } from 'primeng/button';
import { FloatLabelModule } from 'primeng/floatlabel';
import { open, confirm } from '@tauri-apps/api/dialog';
import { DayOfWeek, Schedule, DaySchedule, TimePeriod, Recordings } from '../../interfaces/camera_state';
import { CommonModule, formatNumber } from '@angular/common';
import { CalendarModule } from 'primeng/calendar';
import { Recording } from '../../interfaces/camera_state';



@Component({
    selector: 'files-menu',
    standalone: true,
    templateUrl: './files-menu.component.html',
    styleUrl: './files-menu.component.css',
    changeDetection: ChangeDetectionStrategy.Default,
    encapsulation: ViewEncapsulation.None,
    imports: [
        CalendarModule,
        CommonModule,
        FormsModule]
})

export class FilesMenu implements OnInit{

    private change_detector = inject(ChangeDetectorRef)
    backendSubscriber = inject(BackendSubscriberService);
    
    selectedDateRange: Date[] = [new Date(new Date().setHours(0, 0, 0, 0)), new Date(new Date().setHours(0, 0, 0, 0))];
    recordingsOfSelectedDay : Recordings = {unarchived_recordings : [], archived_recordings : []};

    ngOnInit(): void {
        this.backendSubscriber.backendStateSubject.subscribe((value) => {
            this.recordingsOfSelectedDay = this.updateDisplayedRecordings();
            this.change_detector.detectChanges();
        });

        this.recordingsOfSelectedDay = this.updateDisplayedRecordings();
        this.change_detector.detectChanges();
    }

    updateDisplay()
    {
        this.change_detector.detectChanges();
    }

    onSelectedDateChanged()
    {
        this.recordingsOfSelectedDay = this.updateDisplayedRecordings();
        this.change_detector.detectChanges();
        console.log(this.selectedDateRange);
    }

    isRecordingPlaying(recording : Recording)
    {
        return recording.filepath == this.backendSubscriber.currentCamera?.selected_recording;
    }

    trackByRecording(index : number, recording : Recording) {
        return recording.filepath;
    }

    getRecordingLabel(recording : Recording) : string
    {
        let startDate = new Date(1000 * recording.start_stamp);
        let seconds = formatNumber(recording.duration % 60, 'fr-FR', '2.0-0');
        let minutes = formatNumber(Math.floor(recording.duration / 60), 'fr-FR', '1.0-0');
        return startDate.toLocaleString() + ' ( ' + 
        minutes + 'm' + seconds + 's )';
    }

    getSelectedStampsRange() : number[]
    {
        let startStamp = this.selectedDateRange[0].getTime() / 1000;
        let endStamp = this.selectedDateRange[1].getTime() / 1000 + 24 * 60 * 60;
        return [startStamp, endStamp];
    }

    updateDisplayedRecordings() : Recordings
    {
        let stampRange = this.getSelectedStampsRange();
        let res : Recordings = {unarchived_recordings : [], archived_recordings : []};
        this.backendSubscriber.currentCamera?.recordings.unarchived_recordings.forEach((recording) => {
            if(recording.start_stamp > stampRange[0] && recording.start_stamp < stampRange[1])
            {
                res.unarchived_recordings.push(recording);
            }
        });
        this.backendSubscriber.currentCamera?.recordings.archived_recordings.forEach((recording) => {
            if(recording.start_stamp > stampRange[0] && recording.start_stamp < stampRange[1])
            {
                res.archived_recordings.push(recording);
            }
        });
        return res;
    }    

    dayHasRecordings(day : number, month : number, year : number)
    {
        let res = false;
        this.backendSubscriber.currentCamera?.recordings.unarchived_recordings.forEach((recording) => {
            if(this.sameDay(day, month, year, new Date(recording.start_stamp * 1000)))
            {
                res = true;
            }
        });
        this.backendSubscriber.currentCamera?.recordings.archived_recordings.forEach((recording) => {
            if(this.sameDay(day, month, year, new Date(recording.start_stamp * 1000)))
            {
                res = true;
            }
        });
        return res;
    }

    sameDay(day : number, month : number, year : number, date : Date) : boolean {
        return year === date.getFullYear() &&
            month === date.getMonth() &&
            day === date.getDate();
    }

    async onOpenFolder(_ : MouseEvent, recording : Recording)
    {
        await open({defaultPath: recording.filepath});
    }

    async onRemoveUnarchivedRecordings(_ : MouseEvent)
    {
        let stampRange = this.getSelectedStampsRange();
        emit("frontend_event",{'type' : 'RemoveUnarchivedRecordings', 'content' : {
            'from_stamp' : stampRange[0], 
            'to_stamp' : stampRange[1]}});   
    }

    async onArchiveRecording(_ : MouseEvent, recording : Recording)
    {
        emit("frontend_event",{'type' : 'ArchiveRecording', 'content' : {'recording_filepath' : recording.filepath}});
    }

    async onUnarchiveRecording(_ : MouseEvent, recording : Recording)
    {
        emit("frontend_event",{'type' : 'UnarchiveRecording', 'content' : {'recording_filepath' : recording.filepath}});
    }

    async onPlayRecording(_ : MouseEvent, recording : Recording)
    {
        emit("frontend_event",{'type' : 'SelectRecording', 'content' : {'recording_filepath' : recording.filepath}});
    }
}
