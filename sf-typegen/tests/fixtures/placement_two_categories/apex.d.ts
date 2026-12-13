import { Metadata } from './metadata';
import { ApexOnly, FlowPart, FlowStatus } from './parts';
export type ApexComp = Metadata & { part: FlowPart; status: FlowStatus; only: ApexOnly };
