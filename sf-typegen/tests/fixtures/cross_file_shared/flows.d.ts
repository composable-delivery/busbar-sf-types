import { Metadata } from './metadata';
import { FlowKind, FlowThing } from './flows_types';
export type FlowHolder = Metadata & { thing: FlowThing; kind?: FlowKind };
