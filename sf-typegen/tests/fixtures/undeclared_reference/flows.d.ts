import { Connection } from '@salesforce/core';
export type FlowHolder = {
    ghost: FlowGhost;
    connection: Connection;
};
