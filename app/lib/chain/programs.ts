// Id on-chain (`u32` en oq_core) de cada marca. Se registran con
// `register_program` al desplegar.
import type { BrandKey } from '@/lib/data';

export const PROGRAM_IDS: Record<BrandKey, number> = { ct: 1, cs: 2, up: 3 };
