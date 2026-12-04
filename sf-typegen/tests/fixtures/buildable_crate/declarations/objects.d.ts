import { Metadata } from './metadata';
import { FlowCycle } from './flows';
export type CustomObjectUser = Metadata & {
    flows: FlowCycle[];
};
