import { Metadata } from './metadata';
export type ApexComp = Metadata & { label: string };
export type FlowComp = Metadata & { label: string };
export type CustomObjectComp = Metadata & { both: ZzBoth };
export type ZzBoth = { apex: ApexComp; flow: FlowComp };
