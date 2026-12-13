import { Metadata } from './metadata';
export type ApexComp = Metadata & { shared: ZzShared; leaf: ZzLeaf };
export type CustomObjectComp = Metadata & { shared: ZzShared };
export type ZzShared = { leaf: ZzLeaf };
export type ZzLeaf = { value: string };
