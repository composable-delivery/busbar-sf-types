export type Metadata = { fullName?: string };
export type RoleOrTerritory = Metadata & { name: string };
export type Role = RoleOrTerritory & { parentRole?: string };
export type Territory = RoleOrTerritory & { accessLevel?: string };
export type ZzRoleOrRegion = Metadata & { name: string };
export type ZzRole = ZzRoleOrRegion & { parentRole?: string };
export type ZzRegion = ZzRoleOrRegion & { accessLevel?: string };
