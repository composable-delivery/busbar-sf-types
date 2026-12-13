import { Metadata } from './metadata';
export type ZzWidget = Metadata & { part: ZzPart };
export type ZzGadget = Metadata & { size: number };
export type ApexComp = Metadata & { label: string };
export type ZzPart = { name: string };
