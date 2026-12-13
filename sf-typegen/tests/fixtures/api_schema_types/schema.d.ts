import { ApexComp, CustomObjectComp, FlowComp } from './components';
export type ApiSchemaTypes = {
    ApexComp: ApexComp;
    FlowComp: FlowComp;
    CustomObjectComp: CustomObjectComp;
    ZzSchemaOnly: ZzSchemaOnly;
};
export type ZzSchemaOnly = { note: string };
