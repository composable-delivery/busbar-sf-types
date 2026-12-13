import { Metadata } from './metadata';
import { FlowPart, FlowStatus } from './parts';
export type CustomObjectComp = Metadata & { part?: FlowPart; statuses: FlowStatus[] };
