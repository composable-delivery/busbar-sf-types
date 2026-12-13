import { MetadataWithContent } from './metadata';
import { FlowCycle } from './flows';
export type ApexStatus = 'Active' | 'Inactive';
export type ApexCycle = MetadataWithContent & {
    status: ApexStatus;
    flow?: FlowCycle;
    compiledAt?: Date;
    limits: { maxHeap: number };
};
