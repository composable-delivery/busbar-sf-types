export type Metadata = { fullName?: string };
export type CustomMetadataValue = { field: string; value?: string };
export type CustomMetadata = Metadata & { values: CustomMetadataValue[] };
