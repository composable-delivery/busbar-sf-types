import { Metadata } from './metadata';
import { FlowKind, FlowThing } from './flows_types';
export type CustomObjectHolder = Metadata & { thing: FlowThing; kind: FlowKind };
