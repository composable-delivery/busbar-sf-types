import { Metadata } from './metadata';
export type ApexComp = Metadata & { outer: ZzOuter; leaf: ZzLeaf };
export type ZzOuter = { leaf: ZzLeaf };
export type ZzLeaf = { value: string };
