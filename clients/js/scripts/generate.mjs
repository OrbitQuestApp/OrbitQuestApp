// Genera src/generated desde el IDL de Anchor. Correr después de `anchor build`.
import { rootNodeFromAnchor } from '@codama/nodes-from-anchor';
import { renderVisitor } from '@codama/renderers-js';
import { createFromRoot } from 'codama';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const pkgRoot = path.join(path.dirname(fileURLToPath(import.meta.url)), '..');
const idlPath = path.join(pkgRoot, '..', '..', 'target', 'idl', 'oq_core.json');
const idl = JSON.parse(fs.readFileSync(idlPath, 'utf-8'));

const codama = createFromRoot(rootNodeFromAnchor(idl));
await codama.accept(
  renderVisitor(pkgRoot, {
    deleteFolderBeforeRendering: true,
    formatCode: true,
    syncPackageJson: false,
  }),
);
console.log('Cliente generado en', path.join(pkgRoot, 'src', 'generated'));
