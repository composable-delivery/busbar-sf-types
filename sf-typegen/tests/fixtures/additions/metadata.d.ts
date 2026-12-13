export type Metadata = { fullName?: string };
export type ZzStatus = 'Open' | 'Closed';
export type ZzKind = string;
export type ZzWidget = Metadata & {
    count: number;
    declaredList?: string[];
    declaredOptional?: string;
    status?: ZzStatus;
};
export type ZzNumbers = {
    intRequired: number;
    intOptional?: number;
    intList?: number[];
    longRequired: number;
    longOptional?: number;
    longList?: number[];
    doubleRequired: number;
    doubleOptional?: number;
    doubleList?: number[];
    plain: number;
    kindField?: ZzKind;
    kindList?: ZzKind[];
    listed: string;
    listedOptional?: string;
    untypedList: ZzOpaque[];
};
export type ZzOpaque = unknown;
