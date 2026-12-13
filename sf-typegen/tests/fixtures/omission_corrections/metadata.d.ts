export type Metadata = { fullName?: string };
export type ZzMode = 'Fast' | 'Slow';
export type ZzOptions = Metadata & {
    mode: ZzMode;
    undefinedMode: ZzMode | undefined;
    nullLabel: string | null;
    optionalMode?: ZzMode;
    labels: string[];
    count: number;
    label: string;
};
