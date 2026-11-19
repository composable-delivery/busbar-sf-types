import { Metadata } from './metadata';
import { SharedBits } from './bits';
export type FlowChild = Metadata & SharedBits & { step: string };
