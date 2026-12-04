import { Metadata } from './metadata';
export type Translation = Metadata & {
    fields?: FieldTranslation[];
    rules?: RuleTranslation[];
    tags?: Tag[];
    mode?: Mode;
    notes?: string[];
};
export type Holder = Metadata & { widgets?: Widget[] };
export type Widget = Metadata & { size?: number };
export type FieldTranslation = { name: string; label?: string };
export type RuleTranslation = { code?: string };
export type Tag = { text: string };
export type Mode = 'automatic' | 'manual';
