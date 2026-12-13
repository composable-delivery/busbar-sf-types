import { ApexComp, CustomObjectComp } from './components';
export type DeployResult = { apex: ApexComp[]; objects: CustomObjectComp[]; detail: DeployDetail };
export type DeployDetail = { message: string };
