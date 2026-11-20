export type Metadata = { fullName?: string };
export type ZzStatus = 'Open' | 'Closed';
export type ZzKind = string;
export type ZzWidget = Metadata & {
    count: number;
    declaredList?: string[];
    declaredOptional?: string;
    status?: ZzStatus;
};
