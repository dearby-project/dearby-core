// 웹 묶음을 node로 불러 호출해 보는 검사. 쓰는 법: node packaging/web/check.mjs <묶음 폴더>
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { pathToFileURL } from 'node:url';

// 함수와 준비(top-level await)가 한 모듈에 있어야 한다. 나누고 `export *`로 이으면 번들러(Turbopack)가 다시 내보낸 함수를
// 준비되지 않은 복사본에서 가져와 죽는다(docs/clients.md "겪은 문제")
const source = readFileSync(resolve(process.argv[2], 'index.js'), 'utf8');
assert.match(source, /^export function discoverLine\(/m);
assert.match(source, /^await __wbg_init\(/m);
assert.doesNotMatch(source, /^export \* from/m);
assert.doesNotMatch(source, /^import .* from '\.\/dearby_wasm\.js'/m);

const core = await import(pathToFileURL(resolve(process.argv[2], 'index.js')).href);
// 서울의 2026-11-16 12:41
const now = 1794800460;

assert.deepEqual(core.discoverLine('OPEN', null, { date: '2026-11-24', time: null }, undefined, now), {
  kind: 'CLOSING',
  label: '모집 마감',
  remaining: 'D-8',
  spoken: '모집 마감, 마감까지 8일',
});
assert.deepEqual(core.discoverLine('UPCOMING', { date: '2026-12-01' }, undefined, undefined, now), {
  kind: 'OPENING',
  label: '모집 시작',
  value: '12월 1일 (화)',
  remaining: 'D-15',
  spoken: '모집 시작 12월 1일 (화), 시작까지 15일',
});
assert.deepEqual(core.discoverLine('OPEN', null, { date: '2026-11-16', time: '17:00' }, undefined, now), {
  kind: 'CLOSING',
  label: '모집 마감',
  remaining: '4시간 19분 후',
  spoken: '모집 마감, 마감까지 4시간 19분',
  minutesLeft: 259,
});
assert.equal(core.discoverLine('OPEN', null, null, undefined, now).label, '모집 중');
assert.deepEqual(core.feedLine('OPEN', null, { date: '2026-11-19', time: '17:00' }, undefined, now), {
  kind: 'CLOSING',
  label: '모집',
  value: '17:00 마감',
  spoken: '모집 17:00 마감',
});
assert.equal(core.feedLine('CLOSED', null, null, '2026-11-15', now).label, '활동 종료');
assert.equal(core.feedLine('OPEN', null, { date: '2026-11-31' }, undefined, now), undefined);
assert.equal(core.feedLine('OPEN', null, 'soon', undefined, now), undefined);
assert.deepEqual(core.dayHeading('2026-11-19', now), {
  day: '11월 19일',
  weekday: '목요일',
  text: '11월 19일 목요일',
});
assert.equal(core.dateText('2027-01-05', now), '2027년 1월 5일 (화)');
assert.equal(core.countdownText(now, now + 35 * 60), '35분 후');
assert.equal(core.countdownText(now, now - 60), undefined);

const code = 'q1w2e3r4t5y6u7i8o9p0-_ABCDEFGHIJKLMNOPQRSTU';
const url = core.exchangeUrl('https://dearby.wid.io.kr', code);
assert.equal(url, `https://dearby.wid.io.kr/x#${code}`);
assert.equal(core.exchangeCodeFromUrl(url, 'https://dearby.wid.io.kr'), code);
assert.equal(core.exchangeCodeFromUrl(url, 'https://evil.example'), undefined);
assert.equal(core.exchangeCodeFromFragment(`#${code}`), code);

assert.equal(core.isHandleFormat('jihoo.p'), true);
assert.equal(core.isHandleFormat('Jihoo'), false);
assert.equal(core.handleHint(), '3~20자, 영문 소문자·숫자·밑줄·마침표');
assert.equal(core.normalizeHandle(' Doyun '), 'doyun');
assert.throws(() => core.normalizeHandle('do..yun'), { message: 'DOT' });
assert.deepEqual(core.repeatDates('WEEKLY', [2], '2026-12-02', '2026-12-20', []), [
  '2026-12-02',
  '2026-12-09',
  '2026-12-16',
]);
assert.equal(core.recruitmentStatus(undefined, undefined, now + 10, undefined, 0, now), 'OPEN');
console.log('웹 묶음을 불러 호출했어요');
