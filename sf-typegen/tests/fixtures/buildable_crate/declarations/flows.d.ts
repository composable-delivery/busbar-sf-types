import { Metadata } from './metadata';
import { ApexCycle } from './apex';
export type FlowCycle = Metadata & {
    apex?: ApexCycle;
};
