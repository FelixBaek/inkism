// Node 22+: node frontend/scripts/test-markdown-front-matter.ts
import assert from 'node:assert/strict';
import {splitFrontMatter} from '../src/lib/markdown-front-matter.ts';

// What the Inkism mirror writes.
assert.deepEqual(
  splitFrontMatter('---\nid: "a-1"\ntitle: "회의 \\"주간\\""\ntags: ["회의","업무"]\nnotebook: "업무/2026"\ncreated: "2026-12-05T15:54:00.581Z"\nfavorite: true\n---\n\n# 머리\n\n본문\n'),
  {title: '회의 "주간"', tags: ['회의', '업무'], body: '# 머리\n\n본문\n'},
);
// Obsidian style: block list, bare and single-quoted values, CRLF, BOM, a comment and a nested value.
assert.deepEqual(
  splitFrontMatter('﻿---\r\ntitle: 계획\r\n# note\r\naliases:\r\n  - 다른 이름\r\ntags:\r\n  - \'#일\'\r\n  - 일\r\n  - 여행\r\n---\r\n본문\r\n'),
  {title: '계획', tags: ['일', '여행'], body: '본문\r\n'},
);
assert.deepEqual(splitFrontMatter('---\ntags: [a, "b c", 3]\n---\nx'), {title: '', tags: ['a', 'b c', '3'], body: 'x'});
assert.deepEqual(splitFrontMatter('---\ntags: 하나\ntitle: \'it\'\'s\'\n---\n'), {title: "it's", tags: ['하나'], body: ''});
// Not front matter: no block, a rule followed by prose, or an unclosed block. The source stays as written.
for (const text of ['# 제목\n\n---\ntitle: x\n---\n', '---\n그냥 문장입니다\n---\n본문', '---\ntitle: x\n본문', '']) {
  assert.deepEqual(splitFrontMatter(text), {title: '', tags: [], body: text});
}
// At most 50 tags, none longer than 100 characters.
const many = splitFrontMatter('---\ntags: [' + Array.from({length: 60}, (_, i) => '"t' + i + '"').join(',') + ',"' + 'x'.repeat(101) + '"]\n---\n');
assert.equal(many.tags.length, 50);
console.log('PASS markdown front matter: mirror and Obsidian forms, quoting, CRLF/BOM, non-front-matter left alone, tag limits');
