/**
 * Helpers que Codama no puede derivar del IDL: direcciones SAS (D23), el nonce
 * de attestation y el árbol merkle de nivel 1 (04-formatos).
 * Usan WebCrypto (`crypto.subtle`), disponible en navegadores y Node >= 20.
 */
import {
  type Address,
  getAddressDecoder,
  getAddressEncoder,
  getProgramDerivedAddress,
  getU16Encoder,
  getU32Encoder,
  getI64Encoder,
  getU64Encoder,
  getUtf8Encoder,
} from '@solana/kit';
import { OQ_CORE_PROGRAM_ADDRESS, findSasAuthPda } from './generated';

export const SAS_PROGRAM_ADDRESS =
  '22zoJMtdu4tQc2PzL74ZUT7FrwgB1Udec8DdW4yw4BdG' as Address<'22zoJMtdu4tQc2PzL74ZUT7FrwgB1Udec8DdW4yw4BdG'>;
export const SAS_CREDENTIAL_NAME = 'oq';
export const SAS_SCHEMA_VERSION = 1;
export const NO_EVENT = new Uint8Array(16);

const addr = getAddressEncoder();
const utf8 = getUtf8Encoder();

// ------------------------------------------------------------------ PDAs de oq_core
export async function findSchemaConfigPda(program: Address, index: number) {
  return getProgramDerivedAddress({
    programAddress: OQ_CORE_PROGRAM_ADDRESS,
    seeds: [utf8.encode('schema'), addr.encode(program), new Uint8Array([index])],
  });
}

export async function findBatchRootPda(program: Address, schemaIndex: number, seq: bigint) {
  return getProgramDerivedAddress({
    programAddress: OQ_CORE_PROGRAM_ADDRESS,
    seeds: [
      utf8.encode('batch'),
      addr.encode(program),
      new Uint8Array([schemaIndex]),
      getU64Encoder().encode(seq),
    ],
  });
}

// `findSasAuthPda`, `findStatusListPda`, `findMemberPda`, etc. los genera Codama.

// ------------------------------------------------------------------ PDAs de SAS (D23)
export async function findSasCredentialPda(program: Address) {
  const [sasAuth] = await findSasAuthPda({ program });
  return getProgramDerivedAddress({
    programAddress: SAS_PROGRAM_ADDRESS,
    seeds: [utf8.encode('credential'), addr.encode(sasAuth), utf8.encode(SAS_CREDENTIAL_NAME)],
  });
}

export async function findSasSchemaPda(credential: Address, index: number) {
  return getProgramDerivedAddress({
    programAddress: SAS_PROGRAM_ADDRESS,
    seeds: [
      utf8.encode('schema'),
      addr.encode(credential),
      utf8.encode(`s${index}`),
      new Uint8Array([SAS_SCHEMA_VERSION]),
    ],
  });
}

export async function findSasAttestationPda(credential: Address, sasSchema: Address, nonce: Address) {
  return getProgramDerivedAddress({
    programAddress: SAS_PROGRAM_ADDRESS,
    seeds: [utf8.encode('attestation'), addr.encode(credential), addr.encode(sasSchema), addr.encode(nonce)],
  });
}

export async function findSasEventAuthorityPda() {
  return getProgramDerivedAddress({
    programAddress: SAS_PROGRAM_ADDRESS,
    seeds: [utf8.encode('__event_authority')],
  });
}

// ------------------------------------------------------------------ hashing
export async function sha256(...parts: Uint8Array[]): Promise<Uint8Array> {
  const total = parts.reduce((n, p) => n + p.length, 0);
  const buf = new Uint8Array(total);
  let o = 0;
  for (const p of parts) {
    buf.set(p, o);
    o += p.length;
  }
  return new Uint8Array(await crypto.subtle.digest('SHA-256', buf));
}

/** `nonce = sha256("oq:att:v1" || program || schema_index || subject || event_id)` */
export async function attestationNonce(
  program: Address,
  schemaIndex: number,
  subject: Address,
  eventId: Uint8Array = NO_EVENT,
): Promise<Address> {
  const h = await sha256(
    utf8.encode('oq:att:v1') as Uint8Array,
    addr.encode(program) as Uint8Array,
    new Uint8Array([schemaIndex]),
    addr.encode(subject) as Uint8Array,
    eventId,
  );
  return getAddressDecoder().decode(h);
}

/** Dirección de la attestation SAS de un hecho de nivel 3. */
export async function findFactAttestationPda(
  program: Address,
  schemaIndex: number,
  subject: Address,
  eventId: Uint8Array = NO_EVENT,
) {
  const [credential] = await findSasCredentialPda(program);
  const [sasSchema] = await findSasSchemaPda(credential, schemaIndex);
  const nonce = await attestationNonce(program, schemaIndex, subject, eventId);
  return findSasAttestationPda(credential, sasSchema, nonce);
}

// ------------------------------------------------------------------ merkle nivel 1
export type LeafInput = {
  program: Address;
  schemaIndex: number;
  subject: Address;
  eventId: Uint8Array;
  dataHash: Uint8Array;
  issuedAt: bigint;
  statusListIndex: number;
  statusBit: number;
};

export async function merkleLeaf(l: LeafInput): Promise<Uint8Array> {
  return sha256(
    new Uint8Array([0x00]),
    utf8.encode('oq:leaf:v1') as Uint8Array,
    addr.encode(l.program) as Uint8Array,
    new Uint8Array([l.schemaIndex]),
    addr.encode(l.subject) as Uint8Array,
    l.eventId,
    l.dataHash,
    getI64Encoder().encode(l.issuedAt) as Uint8Array,
    getU32Encoder().encode(l.statusListIndex) as Uint8Array,
    getU16Encoder().encode(l.statusBit) as Uint8Array,
  );
}

function compare(a: Uint8Array, b: Uint8Array): number {
  for (let i = 0; i < a.length; i++) if (a[i] !== b[i]) return a[i] - b[i];
  return 0;
}

/** `nodo = sha256(0x01 || min(a, b) || max(a, b))` */
export async function merkleNode(a: Uint8Array, b: Uint8Array): Promise<Uint8Array> {
  const [lo, hi] = compare(a, b) <= 0 ? [a, b] : [b, a];
  return sha256(new Uint8Array([0x01]), lo, hi);
}

/** Construye el árbol; si un nivel es impar, el último nodo sube sin duplicarse. */
export async function buildMerkleTree(leaves: Uint8Array[]): Promise<Uint8Array[][]> {
  if (leaves.length === 0) throw new Error('árbol vacío');
  const levels = [leaves];
  while (levels[levels.length - 1].length > 1) {
    const cur = levels[levels.length - 1];
    const next: Uint8Array[] = [];
    for (let i = 0; i < cur.length; i += 2) {
      next.push(i + 1 < cur.length ? await merkleNode(cur[i], cur[i + 1]) : cur[i]);
    }
    levels.push(next);
  }
  return levels;
}

export function merkleRoot(levels: Uint8Array[][]): Uint8Array {
  return levels[levels.length - 1][0];
}

export function merkleProof(levels: Uint8Array[][], index: number): Uint8Array[] {
  const proof: Uint8Array[] = [];
  for (const level of levels.slice(0, -1)) {
    const sibling = index ^ 1;
    if (sibling < level.length) proof.push(level[sibling]);
    index = Math.floor(index / 2);
  }
  return proof;
}

export async function verifyMerkleProof(leaf: Uint8Array, proof: Uint8Array[], root: Uint8Array): Promise<boolean> {
  let acc = leaf;
  for (const s of proof) acc = await merkleNode(acc, s);
  return compare(acc, root) === 0 && acc.length === root.length;
}
