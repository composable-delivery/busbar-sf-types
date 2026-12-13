import { Metadata } from './metadata';
import { ZzShared as ZzFirst } from './zz_first';
import { ZzShared as ZzSecond } from './zz_second';
export type ApexComp = Metadata & { first: ZzFirst; second: ZzSecond };
