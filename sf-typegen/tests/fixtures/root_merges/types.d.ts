export type Metadata = { fullName?: string };
export type ApexComp = Metadata & { label: string };
export type CustomObjectComp = Metadata & { apex: ApexComp };
export type ApexResult = { obj: CustomObjectComp };
