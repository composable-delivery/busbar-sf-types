import { Metadata } from './metadata';
export type ParentA = Metadata & { items?: ItemA[] };
export type ParentB = Metadata & { items?: ItemB[] };
export type ParentC = Metadata & { name?: string };
export type ItemA = { a: string };
export type ItemB = { b: string };
