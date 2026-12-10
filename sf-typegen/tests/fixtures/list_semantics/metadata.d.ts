export type Metadata = { fullName?: string };
export type ZzParent = Metadata & {
    items?: ZzItem[];
    steps?: string[];
    others?: ZzItem[];
    named?: ZzNamed[];
    single?: ZzItem;
};
export type ZzGroup = {
    members?: ZzItem[];
};
export type ZzItem = {
    name: string;
    tags?: string[];
};
export type ZzNamed = {
    fullName: string;
    name?: string;
};
