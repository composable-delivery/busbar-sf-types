export type FlowHolder = {
    payload: any;
    detail: unknown;
    bag: object;
    either: string | number;
    pair: [string, number];
    partial: Partial<FlowHolder>;
    callback: () => void;
    literal: 42;
};
