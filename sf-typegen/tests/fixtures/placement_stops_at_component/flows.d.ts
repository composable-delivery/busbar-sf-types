import { Metadata } from './metadata';
export type FlowComp = Metadata & { inner: ZzFlowInner };
export type ZzFlowInner = { value: string };
