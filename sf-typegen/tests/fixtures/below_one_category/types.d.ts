import { Metadata } from './metadata';
export type ApexComp = Metadata & { label: string };
export type CustomObjectComp = Metadata & { holder: ZzHolder };
export type ZzHolder = { apex: ApexComp };
