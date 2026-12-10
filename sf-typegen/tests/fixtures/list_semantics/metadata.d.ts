export type Metadata = { fullName?: string };
export type ZzParent = Metadata & {
    items?: ZzItem[];
    steps?: string[];
    others?: ZzItem[];
    single?: ZzItem;
};
export type ZzItem = {
    name: string;
    tags?: string[];
};
