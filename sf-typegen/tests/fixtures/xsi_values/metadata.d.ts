export type Metadata = { fullName?: string };
export type CustomMetadataValue = { field: string; value?: any; note?: any };
export type CustomMetadata = Metadata & { values: CustomMetadataValue[] };
export type CustomMetadataBundle = Metadata & { records: CustomMetadata[] };
export type CustomMetadataLabel = Metadata & { label: string; payload?: any };
