export type Status = 'Open' | 'Closed';
export type Metadata = {
    fullName?: string;
};
export type Widget = Metadata & {
    active?: boolean;
    label?: string;
    labels?: string[];
    parts?: Part[];
    ratio?: number;
    size?: number;
    sku?: string;
    status?: Status;
    weight?: number;
};
export type Part = {
    name: string;
};
