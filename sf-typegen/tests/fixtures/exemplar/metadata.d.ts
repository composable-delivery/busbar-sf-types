export type Metadata = { fullName?: string };
export type MetadataWithContent = Metadata & { content?: string };
export type ApexCodeUnitStatus = 'Inactive' | 'Active' | 'Deleted';
export type PackageVersion = { majorNumber: number; minorNumber: number; namespace: string };
export type ApexTrigger = MetadataWithContent & {
    apiVersion: number;
    packageVersions?: PackageVersion[];
    status: ApexCodeUnitStatus;
};
