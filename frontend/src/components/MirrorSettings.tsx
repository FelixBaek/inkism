import {useEffect, useState} from 'react';
import {t} from '../i18n';

type Status = {available: boolean; enabled: boolean; folder: string; last_sync: number; notes: number; error: string};

async function mirrorApi(action?: string): Promise<Status> {
  const r = await fetch('/api/mirror', action ? {method: 'POST', headers: {'Content-Type': 'application/json'}, body: JSON.stringify({action})} : undefined);
  const v = await r.json();
  if (!r.ok || !v.ok) throw new Error(v.error || t('요청에 실패했습니다'));
  return v.data as Status;
}

/** 설정 › 백업: 노트를 .md 파일로 한 폴더에 계속 맞춰 쓰는 읽기 전용 사본. 폴더는 호스트의 선택창으로만 고른다. */
export function MirrorSettings({beforeAction}: Readonly<{beforeAction: () => Promise<boolean>}>) {
  const [status, setStatus] = useState<Status | null>(null), [error, setError] = useState(''), [busy, setBusy] = useState(false);
  useEffect(() => { mirrorApi().then(setStatus).catch(e => setError(String(e.message || e))); }, []);
  const run = async (action: string) => {
    setBusy(true); setError('');
    try {
      // 방금 쓴 내용까지 폴더에 들어가도록 먼저 저장한다.
      if (action !== 'disable' && !(await beforeAction())) throw new Error(t('먼저 노트를 저장해 주세요.'));
      setStatus(await mirrorApi(action));
    }
    catch (e) { setError(e instanceof Error ? e.message : String(e)); }
    finally { setBusy(false); }
  };
  if (!status) return error ? <p role="alert">{error}</p> : null;
  const state = !status.enabled ? t('꺼짐')
    : status.last_sync ? t('켜짐 · 노트 {n}개 · {time}에 맞춤', {n: status.notes, time: new Date(status.last_sync).toLocaleString()})
    : t('켜짐');
  return (
    <div className="settings-card">
      <div className="settings-card__text">
        <strong>{t('Markdown 미러 폴더')}</strong>
        <p>{t('노트를 다른 도구와 AI가 읽을 수 있게 .md 파일로 한 폴더에 계속 맞춰 씁니다. 원본은 앱 안에 그대로 있고, 폴더에서 고친 내용은 앱에 반영되지 않습니다. 지운 노트와 잠긴 노트는 쓰지 않습니다.')}</p>
        <p>{t('이 폴더는 암호화되지 않습니다.')}</p>
        <p aria-live="polite">{state}{status.folder && <><br /><code>{status.folder}</code></>}</p>
        {(error || status.error) && <p role="alert">{error || status.error}</p>}
        {!status.available && <p>{t('이 실행 환경에서는 폴더를 고를 수 없습니다.')}</p>}
      </div>
      <div className="settings-card__action">
        <button type="button" className="btn btn-primary" disabled={busy || !status.available} onClick={() => run('choose')}>
          {status.enabled ? t('폴더 바꾸기') : t('폴더 골라 켜기')}
        </button>
        {status.enabled && <button type="button" className="btn" disabled={busy} onClick={() => run('sync')}>{t('지금 맞추기')}</button>}
        {status.enabled && <button type="button" className="btn" disabled={busy} onClick={() => run('disable')}>{t('끄기')}</button>}
      </div>
    </div>
  );
}
