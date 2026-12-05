# Google 로그인 앱 잠금 준비하기

Google 로그인 앱 잠금은 Windows 앱에서만 동작합니다. 켜기 전에 본인의 Google OAuth 클라이언트를 이 PC에 한 번 등록해야 합니다. Inkism은 공용 클라이언트를 싣지 않습니다.

## 1. Google OAuth 클라이언트 만들기

Google Cloud 콘솔에서 본인 프로젝트에 OAuth 클라이언트를 만듭니다. 애플리케이션 유형은 "데스크톱 앱"입니다. 앱은 `openid` 범위만 요청합니다.

만들면 두 값이 나옵니다.

- 클라이언트 ID: `숫자-문자열.apps.googleusercontent.com` 형식
- 클라이언트 보안 비밀번호(비밀값)

## 2. 이 PC에 등록하기

1. Inkism을 닫습니다.
2. 비밀값을 클립보드에 복사합니다.
3. PowerShell에서 아래 명령을 실행합니다. `<클라이언트 ID>` 자리에 본인의 ID를 넣습니다.

```powershell
Get-Clipboard | & "$env:LOCALAPPDATA\Programs\Inkism\Inkism.exe" --register-google-client <클라이언트 ID>
```

비밀값은 표준 입력으로만 받습니다. 명령줄에 쓰지 않으므로 명령 기록과 프로세스 목록에 남지 않습니다. 결과는 대화 상자로 알려 줍니다.

등록하면 `%APPDATA%\Inkism` 폴더에 파일 두 개가 생깁니다.

| 파일 | 내용 |
| --- | --- |
| `google-client.json` | 클라이언트 ID |
| `google-client-secret.dpapi` | Windows DPAPI로 보호한 비밀값. 이 Windows 계정에서만 풀립니다 |

등록을 마치면 클립보드에 남은 비밀값을 지우고, 앱을 다시 열어 설정의 앱 잠금에서 Google 로그인을 켭니다.

## 등록 바꾸기

이미 등록돼 있으면 명령은 아무것도 바꾸지 않고 거절합니다. 다른 클라이언트로 바꾸려면 위 파일 두 개를 직접 지운 뒤 다시 등록합니다. Google 로그인 잠금이 켜져 있다면 먼저 끄고 지우세요. 켜진 채로 지우면 잠금을 풀 수 없게 될 수 있습니다.

## 복구 키를 서버에 맡기기 (선택)

동기화 복구 키를 본인의 중계 서버에 맡기는 기능은 설정 화면이 없습니다. 라이브러리 파일(`notes.db`)과 같은 폴더에 `server-recovery.json`을 직접 만들어야 켜집니다.

```json
{"server_url":"https://relay.example.com","confirmed_server_recovery":true}
```

- `server_url`은 HTTPS 서버 주소만 됩니다. 경로, 끝의 `/`, 계정 정보는 넣을 수 없습니다.
- `confirmed_server_recovery`가 `true`가 아니면 앱은 이 설정을 거절합니다.
- 이 파일은 해당 라이브러리에만 적용됩니다.
