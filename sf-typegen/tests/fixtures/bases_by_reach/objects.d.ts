import { Metadata } from './metadata';
import { ObjectsOnlyBits, SharedBits } from './bits';
export type CustomObjectChild = Metadata & SharedBits & ObjectsOnlyBits & { own: string };
