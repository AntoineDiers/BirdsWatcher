import { Component, OnInit, inject, Input, ViewEncapsulation, ChangeDetectorRef } from '@angular/core';
import { BackendSubscriberService } from '../backend-subscriber.service';
import { TopMenuComponent } from '../top-menu/top-menu.component';
import { ButtonModule } from 'primeng/button';
import { CommonModule } from '@angular/common';
import { SelectedMenu } from '../../interfaces/backend_state';
import { Settings } from '../settings/settings.component';
import { FilesMenu } from '../files-menu/files-menu.component';
import { LiveMenu } from '../live-menu/live-menu.component';

@Component({
    selector: 'side-pannel',
    standalone: true,
    templateUrl: './side-pannel.component.html',
    styleUrl: './side-pannel.component.css',
    encapsulation: ViewEncapsulation.None,
    imports: [TopMenuComponent, ButtonModule, CommonModule, Settings, FilesMenu, LiveMenu]
})

export class SidePannelComponent implements OnInit {

    private change_detector = inject(ChangeDetectorRef);
    private backendSubscriber = inject(BackendSubscriberService);
    minimized : boolean = false;

    ngOnInit(): void {
        this.backendSubscriber.backendStateSubject.subscribe((value) => {
            this.change_detector.detectChanges();
        });
    }

    filesMenuActive() : boolean
    {
        return this.backendSubscriber.backendState?.selected_menu == SelectedMenu[SelectedMenu.Files];
    }

    liveMenuActive() : boolean
    {
        return this.backendSubscriber.backendState?.selected_menu == SelectedMenu[SelectedMenu.Live];
    }

    settingsMenuActive() : boolean
    {
        return this.backendSubscriber.backendState?.selected_menu == SelectedMenu[SelectedMenu.Settings];
    }

    onMinimise(event : MouseEvent)
    {
        this.minimized = true;
    }

    onMaximise(event : MouseEvent)
    {
        this.minimized = false;
    }
}
