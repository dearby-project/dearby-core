// dearby-core에서 만든 파일이에요. 손으로 고치지 말고 dearby-core의 scripts/vendor.sh로 다시 만드세요.
//
// WebAssembly를 이 모듈 안에 글자로 넣어 두고 모듈을 불러올 때 한 번 준비한다(top-level await).
// 그래서 불러온 쪽은 준비를 기다리지 않고 함수를 바로 부른다: 서버 컴포넌트와 클라이언트 컴포넌트가 같은 줄로 쓴다.
import init from './dearby_wasm.js';
import wasm from './dearby_wasm_bg.js';

const text = atob(wasm);
const bytes = new Uint8Array(text.length);
for (let i = 0; i < text.length; i++) bytes[i] = text.charCodeAt(i);
await init({ module_or_path: bytes });

export * from './dearby_wasm.js';
