import { Metadata, MetadataWithContent } from './metadata';
export type ApexWidget = Metadata & { apiVersion: number };
export type ApexScript = MetadataWithContent & { status: string };
export type ApexPart = { label: string };
export type ApexToolSettings = Metadata & { enabled: boolean };
