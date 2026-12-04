import { Metadata } from './metadata';
export type ApexHolder = Metadata & { gated?: ApexGated };
export type ApexGated = Metadata & { holder?: ApexHolder };
export type ZzFree = Metadata & { label?: string };
export type ZzFreeToo = Metadata & { free?: ZzFree };
