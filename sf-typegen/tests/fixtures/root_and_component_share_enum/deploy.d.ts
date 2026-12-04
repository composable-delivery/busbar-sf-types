import { ZzProcessType } from './types';
export type DeployResult = { done: boolean; coverage: ZzCoverage[] };
export type ZzCoverage = { name: string; processType: ZzProcessType };
