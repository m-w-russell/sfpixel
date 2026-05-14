# Bare minimum Satisfactory sign blueprint WASM writer

Build:

```bash
wasm-pack build --target web
```

Use:

```js
import init, { Blueprint } from './pkg/satisfactory_sign_wasm.js';

await init();
const bp = new Blueprint(16, 16);
bp.set_spacing_cm(200);
bp.set_color(0, 0, 1.0, 0.0, 0.0, 1.0);

const sbp = bp.export_sbp();
const cfg = bp.export_sbpcfg('sign grid');

await download('grid.sbp', sbp);
await download('grid.sbpcfg', cfg);

async function download(name, bytes) {
  const blob = new Blob([bytes], { type: 'application/octet-stream' });
  const a = document.createElement('a');
  a.href = URL.createObjectURL(blob);
  a.download = name;
  a.click();
  URL.revokeObjectURL(a.href);
}
```
