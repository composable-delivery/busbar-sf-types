import { Metadata } from './metadata';
export type ApexComp = Metadata & { label: string };
export type ApexResult = { detail: ApexResultDetail; component?: ApexComp };
export type ApexResultDetail = { code: string };
