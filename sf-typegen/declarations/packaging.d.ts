// Types the generator writes that the npm declarations give only in a form it does not read.
//
// `@salesforce/packaging` declares `PackageInstallCreateRequest` as
// `Partial<Pick<PackageInstallRequest, ...>> & Pick<PackagingSObjects.PackageInstallRequest,
// 'SubscriberPackageVersionKey'>`. This file states the same type as a plain object: the
// picked members of `PackagingSObjects.PackageInstallRequest` in its order, every one
// optional but `SubscriberPackageVersionKey`, `Nullable<T>` written `T | null`.
export type PackageInstallCreateRequest = {
    SubscriberPackageVersionKey: string;
    NameConflictResolution?: 'Block' | 'RenameMetadata';
    SecurityType?: 'Custom' | 'Full' | 'None';
    PackageInstallSource?: string;
    Password?: string | null;
    EnableRss?: boolean;
    UpgradeType?: 'delete-only' | 'deprecate-only' | 'mixed-mode' | null;
    ApexCompileType?: 'all' | 'package' | null;
    SkipHandlers?: string | null;
};
