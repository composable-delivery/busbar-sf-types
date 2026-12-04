export type Metadata = { fullName?: string };
export type ApexComp = Metadata & { part: ZzPart };
export type FlowComp = Metadata & { label: string };
export type ZzPart = { name: string };
export type ZzAllTypes = {
    ApexComp: ApexComp;
    FlowComp: FlowComp;
    ZzPart: ZzPart;
};
