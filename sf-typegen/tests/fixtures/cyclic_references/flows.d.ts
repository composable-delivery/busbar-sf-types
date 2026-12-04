import { ApexCycle } from './apex';
export type FlowCycle = {
    apex: ApexCycle;
    leaf: FlowLeaf;
};
export type FlowLeaf = {
    name: string;
};
