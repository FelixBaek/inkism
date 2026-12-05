/** Markdown 가져오기: 파일 맨 앞의 YAML 머리말에서 제목과 태그만 읽고 본문에서 떼어 낸다.
 * Inkism 미러와 Obsidian이 쓰는 단순한 형태만 다룬다. 머리말로 보이지 않으면 원문을 그대로 둔다. */

const BLOCK = /^﻿?---[ \t]*\r?\n([\s\S]*?)\r?\n---[ \t]*(?:\r?\n|$)/;
const MAX_TAGS = 50;

function scalar(raw: string): string {
  const text = raw.trim();
  if (text.startsWith('"')) {
    try {
      const value: unknown = JSON.parse(text);
      if (typeof value === "string") return value;
    } catch {
      /* 따옴표가 맞지 않으면 쓰인 그대로 읽는다 */
    }
  }
  if (text.length >= 2 && text.startsWith("'") && text.endsWith("'")) return text.slice(1, -1).replaceAll("''", "'");
  return text;
}

function inlineList(raw: string): string[] {
  try {
    const value: unknown = JSON.parse(raw);
    if (Array.isArray(value)) return value.filter((item) => typeof item === "string" || typeof item === "number").map(String);
  } catch {
    /* JSON이 아닌 [a, b] */
  }
  return raw.slice(1, -1).split(",").map(scalar);
}

export function splitFrontMatter(source: string): { title: string; tags: string[]; body: string } {
  const none = { title: "", tags: [], body: source };
  const match = BLOCK.exec(source);
  if (!match) return none;
  const lines = match[1].split(/\r?\n/);
  let title = "";
  const tags: string[] = [];
  let key = "";
  for (const line of lines) {
    if (!line.trim() || line.trimStart().startsWith("#")) continue;
    const indented = line.trimStart();
    if (indented.startsWith("-") && /^\s/.test(indented.slice(1))) {
      if (key === "tags") tags.push(scalar(indented.slice(1)));
      continue;
    }
    if (/^\s/.test(line)) continue; // 다른 키의 여러 줄 값
    const colon = line.indexOf(":");
    const name = colon < 0 ? "" : line.slice(0, colon);
    const rest = line.slice(colon + 1);
    // 머리말이 아니라 구분선으로 시작한 글
    if (!/^[A-Za-z_][\w-]*$/.test(name) || (rest !== "" && !/^\s/.test(rest))) return none;
    key = name.toLowerCase();
    const value = rest.trim();
    if (key === "title") title = scalar(value);
    else if (key === "tags" && value) tags.push(...(value.startsWith("[") && value.endsWith("]") ? inlineList(value) : [scalar(value)]));
  }
  const clean = [...new Set(tags.map((tag) => tag.trim().replace(/^#/, "")).filter((tag) => tag && tag.length <= 100))];
  return { title: title.trim(), tags: clean.slice(0, MAX_TAGS), body: source.slice(match[0].length).replace(/^(?:\r?\n)+/, "") };
}
