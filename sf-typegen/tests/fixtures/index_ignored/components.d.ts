import { ZzPart } from './parts';
export type Metadata = { fullName?: string };
export type ApexComp = Metadata & { part: ZzPart };
export type FlowComp = Metadata & { label: string };
