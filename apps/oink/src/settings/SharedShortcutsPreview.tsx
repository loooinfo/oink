import { useState } from 'react';
import { OinkProvider } from 'oink-ui';
import { setLanguage, tr } from '../i18n';
import { DEFAULT_SCOPED_SHORTCUTS, ScopedShortcuts } from './ScopedShortcuts';
import { SettingsNav } from './SettingsNav';
import './settings.css';

// Dev-only visual fixture with local state for saves and receiving changes.
export function SharedShortcutsPreview() {
    const query = new URLSearchParams(location.search);
    setLanguage(query.get('lang') ?? 'zh-Hans');
    const platform = query.get('platform') === 'mac' ? 'mac' : 'win';
    const [rules, setRules] = useState(() => structuredClone(DEFAULT_SCOPED_SHORTCUTS));
    const [receiving, setReceiving] = useState(true);
    return <OinkProvider defaultTheme={query.get('theme') === 'dark' ? 'dark' : 'light'} defaultMotion="reduced">
      <div style={{display:'grid',gridTemplateColumns:'180px minmax(0, 640px)',gap:32,padding:24,boxSizing:'border-box',minHeight:'100vh',background:'var(--ok-surface)'}}>
        <SettingsNav platform={platform} query="" onQuery={() => {}} active="sharedShortcuts" onJump={() => {}}/>
        <section className="setp__sec" style={{alignContent:'start'}}>
          <h2 className="setp__title">{tr('共享快捷键')}</h2>
          <p className="setp__lead">{tr('把本机快捷键映射为设备组执行的快捷键，最多 5 组，可自行命名。')}</p>
          <ScopedShortcuts rules={rules} hotkeys={[]} releaseKeys={[]} platform={platform} devices={[{device:'02'.repeat(32),name:'办公电脑'},{device:'03'.repeat(32),name:'客厅电脑'}]} acceptRemote={receiving} onAcceptRemoteChange={async value => {setReceiving(value);}} onSave={async value => {setRules(value);}}/>
        </section>
      </div>
    </OinkProvider>;
}
