import { FlowThing as Renamed } from './flows';
import { FlowThing as ViaNamed } from './named';
import { FlowThing as ViaStar } from './star';
import { FlowThing as ViaIndex } from './things';
export type FlowUser = {
    renamed: Renamed;
    viaNamed: ViaNamed;
    viaStar: ViaStar;
    viaIndex: ViaIndex;
};
