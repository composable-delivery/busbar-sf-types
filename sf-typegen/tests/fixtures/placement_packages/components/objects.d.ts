import { Metadata } from '@fixture/base/metadata';
import { FlowPart, FlowStatus } from '@fixture/base/parts';
export type CustomObjectComp = Metadata & { part?: FlowPart; statuses: FlowStatus[] };
