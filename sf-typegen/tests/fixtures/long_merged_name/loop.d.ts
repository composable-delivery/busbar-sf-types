import { Metadata } from './metadata';
export type TransactionLoop = Metadata & { next?: DigitalLoop };
export type DigitalLoop = Metadata & { next?: SvcLoop };
export type SvcLoop = Metadata & { next?: MobileLoop };
export type MobileLoop = Metadata & { next?: TransactionLoop };
