import { Metadata } from './metadata';
import { ApexComp } from './apex';
export type FlowComp = Metadata & { apex: ApexComp; part: FlowPartUsed };
export type FlowPartUsed = { name: string };
