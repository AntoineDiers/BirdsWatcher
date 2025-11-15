export enum BackendEvents {
    SendState = 'SendState'
}

export interface BackendEvent {
    type : BackendEvents,
    content : any,
}