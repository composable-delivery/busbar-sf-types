import { Metadata } from './metadata';
export type Kind = 'First' | 'Second' | 'Third';
export type SettableKind = Extract<Kind, 'Third' | 'Second'>;
export type Holder = Metadata & {
    settable?: SettableKind;
};
