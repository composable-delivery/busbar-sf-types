export type Metadata = { fullName?: string };
export namespace ZzAlpha {
    export type ZzShared = { alpha: string };
}
export namespace ZzBeta {
    export type ZzShared = { beta: string };
}
export type ApexComp = Metadata & { alpha: ZzAlpha.ZzShared; beta: ZzBeta.ZzShared };
