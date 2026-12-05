# Inkism 기능 현황

기준: `feat/markdown-mirror` 브랜치(`main` 1d2b942, v0.1.3에서 갈라짐). 2026-12-05와 2026-12-06에 Windows 11에서 점검.

## 읽는 법

| 표시 | 뜻 |
|---|---|
| ✅ 운영중 | 앱을 띄워 실제로 실행해 확인함. 직접 조작했거나, 비고에 적힌 자동 브라우저 테스트가 실제 서버와 엔진으로 통과함 |
| 🟢 구현됨 | 화면과 엔진이 연결돼 있음. 이 PC에서는 실행해 확인하지 못함 |
| ⚙️ 설정 필요 | 구현돼 있으나 외부 설정(릴레이, AI, 키 등)을 넣어야 작동함. 이번에 설정 없이 "미설정" 응답까지만 확인 |
| 🖥️ 앱 전용 | 설치형 Windows 앱에서만 작동. 개발 서버에서는 꺼져 있음을 확인했고, 앱에서의 작동은 이번에 확인하지 않음 |
| ⛔ 미반영 | 엔진에는 있으나 화면에서 쓸 방법이 없음 |
| 🗑️ 제거됨 | 예전에 있었으나 뺀 기능 |

점검 방법: 소스에서 직접 빌드한 개발 서버(`inkism-local-api` + `inkism-engine`, 비암호화 저장소)를 띄우고
화면 조작과 `/api` 호출로 확인했습니다.

2026-12-06에는 저장소의 자동 테스트도 이 PC에서 돌렸습니다. 설치된 Chrome을 `CHROMIUM_PATH`로 지정해 창 없이 실행했습니다.

| 테스트 | 결과 |
|---|---|
| 프런트 스크립트 테스트(`npm run test:unit`) | 74개 모두 통과 |
| 번역 검사(`npm run test:i18n`) | 통과 |
| 브라우저 테스트(`npm run test:browser`) | 86개 모두 통과. backup-stream은 `python3` 명령이 없어 `INKISM_TEST_PYTHON`으로 Python 경로를 줌 |
| local-api Rust 테스트 | 130개 통과 |

엔진·동기화·런타임의 Rust 테스트와 암호화 빌드 테스트는 이 PC에서 돌리지 않았고, CI의 Windows 작업에서 통과합니다. 암호화 앱은 이 PC에서 빌드하지 못해, 2026-12-06에 CI의 Windows 작업이 올린 빌드(`windows-validation`, 앱의 정보 화면에 `0.1.2 (f2168b3)`)를 설치해 손으로 확인했습니다. 앱 창은 WebView2 디버깅 포트로 조작했습니다.

## 노트와 보관함

| 기능 | 상태 | 비고 |
|---|---|---|
| 새 노트 만들기, 제목·본문 입력 | ✅ 운영중 | 화면에서 작성 → 목록에 표시 확인 |
| 자동 저장 | ✅ 운영중 | 입력 3초 뒤 엔진에 revision 1로 저장됨 |
| 노트 목록, 통계 | ✅ 운영중 | |
| 수정 저장, 동시 수정 충돌 막기 | ✅ 운영중 | 옛 revision으로 덮어쓰기는 거절됨 |
| 서버를 껐다 켠 뒤 데이터 유지 | ✅ 운영중 | 노트 2개, 태그, revision 그대로 |
| Markdown 노트(원문 그대로 저장) | ✅ 운영중 | 저장한 원문과 읽은 원문이 같음 |
| 폴더(노트북) 만들기 | ✅ 운영중 | 중첩·아이콘·색·설명은 🟢 |
| 무작위 노트 | ✅ 운영중 | |
| 즐겨찾기, 고정 | ✅ 운영중 | 설정 뒤 즐겨찾기 목록에 표시 확인 |
| 보관, 읽기 전용 | ✅ 운영중 | 보관한 노트가 보관함에만 나오고, 읽기 전용 노트의 저장이 거절됨 |
| 휴지통으로 보내기, 복원 | ✅ 운영중 | |
| 휴지통 자동 삭제 기간 | 🟢 구현됨 | 기간 설정 저장·조회만 확인. 기간이 지나 실제로 지워지는 것은 확인하지 않음 |
| 태그 달기, 태그 목록 | ✅ 운영중 | |
| 태그 색, 이름 바꾸기·합치기와 되돌리기 | ✅ 운영중 | 자동 브라우저 테스트 통과(tags, tags-preview) |
| 새 노트 기본 폴더·태그 | ✅ 운영중 | 설정 저장·조회 확인 |
| 오늘의 노트 | ✅ 운영중 | 누르면 오늘 날짜 제목의 노트가 생김 |
| 탭, 분할 편집, 이름 바꾸기(F2) | ✅ 운영중 | 자동 브라우저 테스트 통과(tabs-layout, tabs-dnd, split) |
| 템플릿, 유형 프리셋 | ✅ 운영중 | 자동 브라우저 테스트 통과(type-presets) |
| 노트 합치기(미리보기·되돌리기) | ✅ 운영중 | 자동 브라우저 테스트 통과(merge-preview) |
| 하위 페이지, 문서 스타일 | ✅ 운영중 | 자동 브라우저 테스트 통과(document-tools) |
| 초안 복구(비정상 종료 뒤) | 🟢 구현됨 | 스크립트 테스트(draft-journal, draft-recovery)만 통과. 앱을 강제 종료해 보지는 않음 |
| 폴더 휴지통(삭제하면 휴지통으로, 복원·영구 삭제) | ✅ 운영중 | 2026-12-06 추가. 지운 노트 보기의 "지운 폴더"에서 복원 확인. 자동 삭제 기간은 폴더에 적용되지 않음 |
| 빠른 기록(Ctrl+Shift+N) | 🗑️ 제거됨 | v0.1.3에서 삭제 |
| 일반 텍스트 노트 새로 만들기 | 🗑️ 제거됨 | 빠른 기록과 함께 사라짐. 기존 노트는 열림 |

## 편집기

| 기능 | 상태 | 비고 |
|---|---|---|
| 서식 편집(제목, 목록, 표, 코드, 인용, 강조, 정렬, 색, 글꼴) | ✅ 운영중 | 자동 브라우저 테스트 통과(rich-modes, rich-compat, format-race) |
| HTML·Markdown 원문 편집 탭 | ✅ 운영중 | Markdown 탭 전환 확인 |
| 형식 변환(HTML ↔ Markdown) | ✅ 운영중 | 자동 브라우저 테스트 통과(source-first, markdown-export) |
| 슬래시 메뉴(콜아웃, 토글, 수식, 다이어그램, 이미지·영상·음성, 임베드, 3D, CSV, 이모지) | ✅ 운영중 | 자동 브라우저 테스트 통과(model-loading, media-recovery, mermaid-tools). 녹음은 마이크 권한 필요 |
| 수식(LaTeX), Mermaid 다이어그램 | ✅ 운영중 | 자동 브라우저 테스트 통과(math-diagnostics, mermaid-tools) |
| 블록 도구(끌기, 블록 메뉴, 문단 링크) | ✅ 운영중 | 자동 브라우저 테스트 통과(block-links) |
| 노트 안 찾기·바꾸기 | ✅ 운영중 | 자동 브라우저 테스트 통과(writing-tools, split-search) |
| 용어 정의(Ctrl+G), 용어집 | ✅ 운영중 | 자동 브라우저 테스트 통과(term-definition). AI 설명은 ⚙️ |
| 노트 임베드 | ✅ 운영중 | 자동 브라우저 테스트 통과(note-preview) |
| 재시작 뒤에도 남는 실행 취소 | ✅ 운영중 | 자동 브라우저 테스트 통과(restart-history, restart-rich-history) |
| 편집기 글꼴·폭·확대 설정 | ✅ 운영중 | 자동 브라우저 테스트 통과(editor-settings) |
| 시스템 글꼴 목록 | ✅ 운영중 | Windows에서만 |
| 글꼴 파일 올리기 | ✅ 운영중 | 자동 브라우저 테스트 통과(settings-resources) |
| 큰 노트 부분 로딩 편집기 | ✅ 운영중 | 기본으로 켜져 있음 |

## 검색과 연결

| 기능 | 상태 | 비고 |
|---|---|---|
| 전문 검색(AND, NOT, 구문) | ✅ 운영중 | 세 가지 모두 결과 확인 |
| 검색 프리셋, 전체 검색 패널 | ✅ 운영중 | 자동 브라우저 테스트 통과(search-presets, global-search-navigation, global-search-paged) |
| 할 일 모아보기 | ✅ 운영중 | 자동 브라우저 테스트 통과(task-overview) |
| 위키 링크 `[[제목]]`, 백링크 | ✅ 운영중 | Markdown 노트의 링크가 대상 노트 백링크 1건으로 잡힘 |
| 언급, 참조 미리보기 | ✅ 운영중 | 자동 브라우저 테스트 통과(backlink-context, reference-bounded, note-preview) |
| 속성·별칭·관계, 관계 그래프 | ✅ 운영중 | 자동 브라우저 테스트 통과(knowledge, typed-relations, connections-paged) |
| 비슷한 노트(의미 색인) | ⚙️ 설정 필요 | AI 임베딩 모델 필요. 모의 AI로 도는 자동 테스트(similar-notes, semantic-space)는 통과 |
| 내 노트에 묻기 | ⚙️ 설정 필요 | AI 필요. 모의 AI로 도는 자동 테스트(note-answer, semantic-answer)는 통과 |
| 위키 갱신 제안 | ⚙️ 설정 필요 | AI 필요. 모의 AI로 도는 자동 테스트(wiki-update)는 통과 |
| `outgoing_links`, 옛 `merge_notes`·`change_tag` | ⛔ 미반영 | 화면은 새 방식(나가는 참조, 미리보기 있는 합치기·태그 변경)을 씀. 옛 호출은 호환용으로만 남아 있음 |

## 작업 도구

| 기능 | 상태 | 비고 |
|---|---|---|
| 설정 창(12개 구역) | ✅ 운영중 | 열림 확인 |
| 캔버스 보드, 북마크, 화이트보드 | ✅ 운영중 | 자동 브라우저 테스트 통과(canvas-attachments, canvas-groups, whiteboard, collection-management) |
| 발표 모드, 발표 HTML 내보내기 | ✅ 운영중 | 자동 브라우저 테스트 통과(presentation, presentation-export) |
| PDF 보기, 각주 | ✅ 운영중 | 자동 브라우저 테스트 통과(footnote-navigation, document-tools) |
| 명령 팔레트, 단축키 바꾸기 | ✅ 운영중 | 자동 브라우저 테스트 통과(discovery-commands, command-history) |
| CSV 도구 | ✅ 운영중 | 자동 테스트(table-quality)가 이 PC에서도 통과 |
| 테마(밝게·어둡게·직접 만들기) | ✅ 운영중 | 자동 브라우저 테스트 통과(custom-theme) |
| 플러그인(JSON, 실행형) | ✅ 운영중 | 자동 브라우저 테스트 통과(plugins, executable-plugin) |
| 언어(한국어, 영어, 중국어, 일본어) | ✅ 운영중 | 번역 검사 통과(2,422개 문구가 세 언어 모두 번역됨) |

## 첨부, 기록, 백업

| 기능 | 상태 | 비고 |
|---|---|---|
| ZIP 백업 내보내기 | ✅ 운영중 | ZIP 응답 확인 |
| 외부 편집 폴더 내보내기(.md 폴더 ZIP) | ✅ 운영중 | ZIP 응답 확인 |
| Markdown 미러 폴더(자동, 읽기 전용) | ✅ 운영중 | `feat/markdown-mirror` 브랜치. 저장 약 3초 뒤 `.md`에 반영, 설정 카드로 켜기 확인. 폴더 선택창은 🖥️ 앱 전용(개발 서버는 `--mirror-folder`) |
| 외부 편집 폴더 감시·되가져오기 | ✅ 운영중 | 자동 브라우저 테스트 통과(portable-library, portable-sync, portable-sync-ui). 설정 창이 열려 있을 때만 동작 |
| 백업에서 복원(ZIP, JSON) | ✅ 운영중 | 새 저장소에 ZIP과 JSON을 각각 복원해 노트 6개와 폴더가 들어오는 것 확인. ZIP으로 복원한 곳에 같은 내용의 JSON을 또 가져오면 노트가 중복됨 |
| Markdown 파일 가져오기 | ✅ 운영중 | 2026-12-06 보완: 파일 머리말의 제목·태그를 노트 속성으로 읽고 본문에서 뺌. 첨부는 가져오지 않음 |
| 첨부 올리기·내려받기 | ✅ 운영중 | 자동 브라우저 테스트 통과(source-attachments, canvas-attachments). 파일당 1GB |
| 버전 기록, 버전 복원 | ✅ 운영중 | 수정 뒤 기록 1개 생성, 옛 버전으로 복원 확인 |
| 버전 비교, 이름 붙인 버전 | ✅ 운영중 | 자동 브라우저 테스트 통과(named-versions, named-restore-race, encrypted-versions) |
| 노트별 내보내기(HTML, Markdown ZIP), 인쇄 | ✅ 운영중 | 자동 브라우저 테스트 통과(preview-export, markdown-export) |
| 노트별 PDF 내보내기 | 🖥️ 앱 전용 | Edge로 변환 |
| 노트만 JSON으로 내려받기 | ✅ 운영중 | 2026-12-06 추가. 설정 › 백업. 내보내기 응답에 노트 5개 확인, 버튼 자체는 누르지 않음 |

## 알림, 클리퍼, 공유

| 기능 | 상태 | 비고 |
|---|---|---|
| 노트 알림 설정, 기한 지난 알림 조회 | ✅ 운영중 | |
| 알림 반복, 미루기 | ✅ 운영중 | 자동 브라우저 테스트 통과(reminders, reminder-actions) |
| Windows 알림, 백그라운드 알림 | 🖥️ 앱 전용 | |
| 웹 클리퍼(브라우저 확장) | 🖥️ 앱 전용 | 확장 설치와 연결 필요 |
| 공개 공유 사본, 초대 링크, 도메인 | ⚙️ 설정 필요 | 릴레이 서버 필요 |

## 동기화와 보안

| 기능 | 상태 | 비고 |
|---|---|---|
| 기기 간 암호화 동기화 | ⚙️ 설정 필요 | 릴레이 서버 주소·토큰 필요. 현재 미설정. 이 PC에서 빌드한 실제 릴레이로 기기 2대 테스트는 통과(`frontend/scripts/e2e-sync-device-journeys.ts`: 버전 기록, 그림 첨부, 오프라인 편집 충돌) |
| 서버 버전 기록 | ⚙️ 설정 필요 | 동기화 필요. 위 기기 2대 테스트에서 이름 붙인 버전의 만들기·이름 바꾸기·지우기가 오감 |
| 저장소 암호화(SQLCipher + DPAPI) | ✅ 운영중 | 암호화 빌드에서만. 위 설치 앱(`f2168b3`)에서 2026-12-06에 확인: 새로 만든 `notes.db`의 첫 16바이트가 `SQLite format 3`이 아니고 `notes.db.storage-key`가 함께 생김. 앱 창에서 쓴 노트가 앱을 껐다 켠 뒤에도 남음. 암호화 빌드의 자동 테스트는 CI의 Windows 작업에서만 돌았음 |
| 암호화 사본 만들기, 다른 저장소 열기 | 🖥️ 앱 전용 | |
| 노트별 비밀번호 금고 | ✅ 운영중 | 금고 만들기, 노트 보관, 해제 확인 |
| 금고 노트 모두 해제, 금고 삭제 | ✅ 운영중 | 2026-12-06 추가. 설정 › 앱 잠금. 금고 노트가 일반 노트로 돌아오고 금고가 없어지는 것 확인 |
| Google 로그인 앱 잠금 | 🖥️ 앱 전용 + ⚙️ | 본인의 Google OAuth 클라이언트를 `--register-google-client` 명령으로 등록해야 함 ([안내](google-sign-in.ko.md)). 등록 명령은 저장 로직 테스트만 했고 실제 Google 로그인으로는 확인하지 못함 |
| Google로 복구 키 맡기기 | ⛔ 미반영 | 설정 화면 없음. 본인의 Google OAuth 클라이언트와 릴레이 서버가 있어야 함. 손으로 켜는 파일 형식은 [안내](google-sign-in.ko.md)에 적음 |

## AI

| 기능 | 상태 | 비고 |
|---|---|---|
| 로컬 CLI로 AI 쓰기 | ✅ 운영중 | 이 PC에서 claude, codex 감지됨. 실제 호출은 안 해 봄 |
| AI 연결 설정(OpenAI 호환 주소) | ⚙️ 설정 필요 | 키 저장은 🖥️ 앱 전용 |
| 편집기 AI(다듬기, 번역, 요약 등), AI 블록 | ⚙️ 설정 필요 | 모의 AI로 도는 자동 테스트(ai-settings, ai-cancel)는 통과 |
| 외부 AI용 읽기 전용 API | ✅ 운영중 | 켜기, 토큰 만들기, 목록·검색·본문·변경 조회, 토큰 없는 요청 거절, 회수 확인. 안내: `docs/agent-api.ko.md` |
| MCP 연결 도구(`inkism-agent-mcp`) | ✅ 운영중 | 도구 4개 목록과 검색 호출 확인. 소스에서 빌드해야 하며 설치형 앱에는 들어 있지 않음. 안내: `docs/agent-api.ko.md` |

## 앱과 플랫폼

| 기능 | 상태 | 비고 |
|---|---|---|
| 앱 안 업데이트 | 🖥️ 앱 전용 | 개발 빌드는 주소 미설정 |
| 창 조작 버튼, `note://` 링크 | 🖥️ 앱 전용 | |
| 명령줄 도구(`tools/inkism-cli.mjs`) | ✅ 운영중 | 실제 엔진으로 목록 조회 확인. 도구 자체 테스트는 Unix 전용이라 이 PC에서는 실패 |
| Android, iOS, macOS | ⛔ 미반영 | 코드 경로만 있고 배포물 없음. Windows PC에서는 만들거나 확인할 수 없음 |

## 저장 방식과 AI·다른 도구에서 읽기

현재 노트는 `.md` 파일이 아니라 SQLite 데이터베이스 한 개에 들어 있습니다.

| 항목 | 현재 |
|---|---|
| 저장 위치 | `notes.db`와 곁 파일(`.search` 검색 색인, `.attachments` 첨부) |
| 본문 형식 | 노트마다 `html`(기본, 서식 편집기), `markdown`(원문 그대로), `text` 중 하나 |
| 암호화 | 설치형 앱은 새 저장소를 SQLCipher로 암호화. 암호화되면 다른 도구는 파일을 직접 못 읽음 |
| 검색 | 전문 검색 색인(FTS5)은 항상 만들어짐 |
| 임베딩 | AI 임베딩 모델을 설정했을 때만 만들어짐. 설정이 없으면 대기만 쌓임(점검 시 대기 1건, 색인 0건) |

다른 도구나 AI가 노트를 읽는 길은 지금 다섯 가지입니다.

| 길 | 상태 | 읽히는 모양 |
|---|---|---|
| 외부 편집 폴더 | ✅ 내보내기 확인 | Markdown 노트는 YAML 머리말이 붙은 `.md`, 서식 노트는 `.html`. 파일 이름은 노트 ID. 암호화되지 않은 사본 |
| 외부 AI용 읽기 전용 API | 🟢 구현됨 | `127.0.0.1:47832/agent/v1`의 목록·검색·본문. 토큰별로 폴더·태그 범위 제한 |
| Markdown 미러 폴더 | ✅ 운영중 | `폴더/제목.md`, YAML 머리말, 첨부는 `_attachments/`. 서식 노트도 Markdown으로 변환. 지운 노트·잠긴 노트 제외. 암호화되지 않은 사본 |
| MCP 연결 도구 | ✅ 운영중 | 위 API를 MCP 도구 4개로 감싼 실행 파일. 소스에서 빌드 |
| 노트만 JSON으로 내려받기 | ✅ 운영중 | 설정 › 백업. 첨부 없이 노트·폴더·태그를 JSON 파일 하나로 |

## 직접 실행하기

```sh
npm --prefix frontend ci
cargo build --release --manifest-path core/runtime-core/Cargo.toml
cargo build --locked --manifest-path core/local-api/Cargo.toml
core/local-api/target/debug/inkism-local-api.exe --db <노트 DB 경로> --engine core/runtime-core/target/release/inkism-engine.exe
```

브라우저에서 `http://127.0.0.1:47831`을 엽니다. `localhost`로 열면 "invalid host"로 거절됩니다.

Windows 앱 창으로 띄우려면 셸도 빌드합니다.

```sh
cargo build --locked --release --manifest-path desktop-tauri/src-tauri/Cargo.toml
```

`inkism.exe`와 `inkism-engine.exe`를 같은 폴더에 두고 실행합니다. 2026-12-05에 이 방법으로 창이 뜨고
엔진이 붙는 것까지 확인했습니다. 다만 암호화 엔진(`--features encrypted-storage`)은 Windows에서 OpenSSL
빌드 도구(Perl, nmake)가 없으면 빌드되지 않으므로, 이렇게 만든 앱은 `--create-plaintext`로 띄운
비암호화 저장소만 엽니다. 암호화 저장소는 Linux에서 교차 빌드한 릴리스 배포물로 써야 합니다.
