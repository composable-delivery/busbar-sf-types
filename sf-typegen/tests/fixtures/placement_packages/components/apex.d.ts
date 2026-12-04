import { Metadata } from '@fixture/base/metadata';
import { ApexOnly, FlowPart, FlowStatus } from '@fixture/base/parts';
export type ApexComp = Metadata & { part: FlowPart; status: FlowStatus; only: ApexOnly };
