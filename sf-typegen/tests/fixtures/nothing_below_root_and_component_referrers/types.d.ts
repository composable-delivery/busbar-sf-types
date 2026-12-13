import { Metadata } from './metadata';
import { ZzLeaf } from './leaf';
export type ApexComp = Metadata & { leaf: ZzLeaf };
export type CustomObjectComp = Metadata & { label: string };
