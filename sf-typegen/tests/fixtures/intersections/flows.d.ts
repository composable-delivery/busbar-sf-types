import { FlowRemoteBase } from './bases';
export type FlowBase = {
    label: string;
    note?: string;
};
export type FlowExtra = {
    extra: number;
};
export type FlowOneBase = FlowBase & { own: boolean };
export type FlowTwoBases = FlowBase & FlowExtra & { own: boolean };
export type FlowMiddle = FlowBase & { middle: string };
export type FlowNested = FlowMiddle & { own: boolean };
export type FlowRemote = FlowRemoteBase & { own: boolean };
export type FlowOverride = FlowBase & { note: string; own: boolean };
