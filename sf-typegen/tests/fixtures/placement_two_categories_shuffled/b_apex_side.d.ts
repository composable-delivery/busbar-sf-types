import { Metadata } from './m_base';
import { ApexOnly, FlowPart, FlowStatus } from './z_parts';
export type ApexComp = Metadata & { part: FlowPart; status: FlowStatus; only: ApexOnly };
