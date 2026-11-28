# 04 — Formatos

Hash: **SHA-256** en todo (`solana_program::hash` on-chain, `@noble/hashes` off-chain).
`||` = concatenación de bytes. Los enteros van en little-endian. `program` = dirección de la cuenta `Program` (no el program ID).

## Nonce de attestation SAS (nivel 3)
```
nonce = sha256("oq:att:v1" || program || schema_index(u8) || subject || event_id)
```
Se usa como `Pubkey` (32 bytes, no necesita estar en la curva). El mismo hecho siempre da el mismo nonce, así que la emisión duplicada falla.

## Hoja merkle (nivel 1)
```
data_hash = sha256(payload_canónico)          // ver "Payload" abajo
leaf      = sha256(0x00 || "oq:leaf:v1" || program || schema_index(u8) || subject
                   || event_id || data_hash || issued_at(i64) || status_list_index(u32) || status_bit(u16))
nodo      = sha256(0x01 || min(a, b) || max(a, b))      // pares ordenados
```
- Los prefijos `0x00` y `0x01` separan hojas de nodos internos (evitan ataques de segunda preimagen).
- Los pares ordenados permiten pruebas sin indicar izquierda o derecha.
- Si el número de hojas es impar, el último nodo sube sin duplicarse.
- `issued_at` lo fija el batcher y debe ser `<=` `BatchRoot.created_at`.

## Payload canónico
JSON canonicalizado según RFC 8785 (JCS), en UTF-8, **sin PII**. Ejemplos:

```json
// Asistencia
{ "t": "attendance", "v": 1, "checkin": 1764300000, "method": "nfc_sun" }

// Actividad curricular
{ "t": "activity", "v": 1, "course": "SIS-301", "credits": 2, "term": "2026-2" }
```
Los datos personales (nombre, CI, notas detalladas) van solo en la credencial off-chain que guarda el usuario. El payload on-chain y el `data_hash` nunca los incluyen.

## Credencial off-chain (la que guarda el usuario, nivel 1)
```json
{
  "v": 1,
  "cluster": "mainnet-beta",
  "program": "<pubkey Program>",
  "schema_index": 0,
  "subject": "<pubkey wallet>",
  "event_id": "<uuid>",
  "payload": { ... },
  "issued_at": 1764300000,
  "batch": { "seq": 12, "root": "<hex>", "status_list_index": 0, "status_bit": 1534 },
  "proof": ["<hex>", "<hex>", "..."]
}
```

**Verificación por un tercero (nivel 1):**
1. Recalcular `data_hash` y `leaf`.
2. Recorrer `proof` hasta obtener la raíz y compararla con `BatchRoot(program, schema_index, seq).root`.
3. Que el bit `status_bit` de `StatusList(status_list_index)` esté en 0.
4. Si el schema tiene `expiry_secs`, que `issued_at + expiry_secs > now`.

No hace falta revisar el `IssuerGrant` (D19): si existe el `BatchRoot`, el programa ya validó el grant al momento de crearlo.

**Verificación por un tercero (nivel 3):**
1. Leer `Program` y `SchemaConfig(program, schema_index)`; que `anchor_level == 3`.
2. Calcular `nonce` (arriba) y derivar la attestation: `["attestation", program.sas_credential, schema.sas_schema, nonce]` bajo `SAS_PROGRAM_ID` (D23).
3. Que la cuenta exista y su `owner == SAS_PROGRAM_ID`. Si no existe, nunca se emitió o fue revocada.
4. Que `expiry == 0 || expiry > now`.
5. Opcional: deserializar `data` según el schema SAS y comparar `data_hash` con el payload presentado.

Para títulos universitarios, se puede envolver opcionalmente en **Open Badges 3.0 / W3C VC 2.0** (fase 2), con `credentialStatus` apuntando a nuestra `StatusList`.

## Data de attestation SAS (nivel 3)
Se define un schema SAS por cada `SchemaConfig` de nivel 3. Ejemplos de layout (campos SAS):

| Schema | Campos |
|---|---|
| `degree_v1` | `degree_code: String(≤32)`, `awarded_at: i64`, `data_hash: [u8;32]` |
| `identity_level_v1` | `level: u8`, `method: u8`, `provider_ref_hash: [u8;32]`, `verified_at: i64` |

`provider_ref_hash = sha256(salt_secreto || id_del_proveedor_KYC)`. El salt lo guarda OrbitQuest.

## Prueba de vínculo entre programas (off-chain)
Cuando el usuario quiere demostrar que dos seudónimos son suyos:
```
msg = "oq:link:v1|" || cluster || "|" || wallet_A || "|" || wallet_B || "|" || verifier_nonce || "|" || expires_at
```
El usuario firma `msg` con **ambas** wallets (Privy `signMessage`). El verificador comprueba las dos firmas, su `verifier_nonce` y que no haya vencido. Esto no toca la cadena.

## Mapeo usuario ↔ wallets (BD de OrbitQuest, nunca on-chain)
```
member_wallets(user_id, program_id, privy_wallet_index, address, created_at)
UNIQUE(user_id, program_id), UNIQUE(address)
```
