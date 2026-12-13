export type Metadata = { fullName?: string };
export type SecuritySettings = Metadata & { enableAuditFieldsInactiveOwner?: boolean };
export type IndustriesManufacturingSettings = Metadata & { enableIndManufacturing?: boolean };
export type Widget = Metadata & { label: string };
export type Gadget = Metadata & { label: string };
export type Settings = Metadata & { label: string };
export type PasswordSettings = { minimumLength?: number };
