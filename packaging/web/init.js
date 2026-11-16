
// ── 여기부터는 dearby-core의 packaging/web/init.js ──
// WebAssembly를 이 모듈을 불러올 때 한 번 준비한다(top-level await). 불러온 쪽은 준비를 기다리지 않고 함수를 바로 부른다.
// 함수와 준비가 한 모듈에 있어야 한다: 준비하는 모듈과 함수를 가진 모듈을 나누고 `export *`로 이으면, 번들러(Turbopack)가
// 다시 내보낸 함수를 준비되지 않은 복사본에서 가져와 `__wbindgen_malloc`을 읽다 죽는다.
import dearbyWasmBase64 from './dearby_wasm_bg.js';

const dearbyWasmText = atob(dearbyWasmBase64);
const dearbyWasmBytes = new Uint8Array(dearbyWasmText.length);
for (let i = 0; i < dearbyWasmText.length; i++) dearbyWasmBytes[i] = dearbyWasmText.charCodeAt(i);
await __wbg_init({ module_or_path: dearbyWasmBytes });
