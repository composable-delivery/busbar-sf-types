import { Metadata } from './metadata';
import { FlowPart, FlowStatus } from './parts';
export type ApexComp = Metadata & { part: FlowPart; status: FlowStatus };
