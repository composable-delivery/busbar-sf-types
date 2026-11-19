export type Metadata = { fullName?: string };
export type PermissionSet = Metadata & { label: string };
export type MutingPermissionSet = PermissionSet & { muted?: boolean };
