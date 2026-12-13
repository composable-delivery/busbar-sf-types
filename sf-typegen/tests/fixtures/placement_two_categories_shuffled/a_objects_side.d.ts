import { FlowStatus, FlowPart } from './z_parts';
import { Metadata } from './m_base';
export type CustomObjectComp = Metadata & { part?: FlowPart; statuses: FlowStatus[] };
