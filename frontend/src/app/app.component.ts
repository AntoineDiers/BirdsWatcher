import { Component, OnInit } from '@angular/core';
import { SidePannelComponent } from './side-pannel/side-pannel.component';
import { VideoView } from './video-view/video-view.component';
import { appWindow } from '@tauri-apps/api/window'

@Component({
    selector: 'app-root',
    standalone: true,
    templateUrl: './app.component.html',
    styleUrl: './app.component.css',
    imports: [SidePannelComponent, VideoView]
})

export class AppComponent implements OnInit 
{
    ngOnInit(): void {
        document
        .getElementById('titlebar-minimize')!
        .addEventListener('click', () => appWindow.minimize())
        document
        .getElementById('titlebar-maximize')!
        .addEventListener('click', () => appWindow.toggleMaximize())
        document
        .getElementById('titlebar-close')!
        .addEventListener('click', () => appWindow.close())
    }
}
