import { ApexComp, FlowComp } from './components';
export type ZzP = { apex: ApexComp; q?: ZzQ };
export type ZzQ = { flow: FlowComp; p?: ZzP };
