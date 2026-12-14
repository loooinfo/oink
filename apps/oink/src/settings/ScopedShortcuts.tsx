import { useEffect, useId, useRef, useState } from 'react';
import { Button, Icon, Input, Switch } from 'oink-ui';
import { tr } from '../i18n';
import type { Hotkey, ScopedShortcut, ShortcutScope } from '../api/types';
import type { Platform } from '../window/DesktopWindow';
import { ShortcutRecorder } from './Shortcuts';

export const MAX_SCOPED_SHORTCUTS = 5;
export const DEFAULT_SCOPED_SHORTCUTS: ScopedShortcut[] = [{
    id: 'show-desktop', name: '显示桌面', keys: ['Ctrl', 'Alt', 'Shift', 'D'],
    enabled: false, scope: 'all', include_self: true, devices: [],
    action: {kind: 'custom', windows: ['Meta', 'D'], macos: ['F11']},
}];
export const shortcutKeys = (keys: string[]) => keys.map(k => k === 'Ctrl' ? 'Control' : k).join('+');
export const recordedKeys = (value: string) => value.split('+').filter(Boolean).map(k => k === 'Control' ? 'Ctrl' : k);
const canonical = (keys: string[]) => keys.map(k => k === 'Control' ? 'Ctrl' : k).sort().join('+');

// Older backends and saved snapshots can still contain the two original presets.
export function editableShortcut(rule: ScopedShortcut): ScopedShortcut {
    if (rule.action.kind === 'custom') return rule;
    return {...rule, action: rule.action.kind === 'show_desktop'
        ? {kind: 'custom', windows: ['Meta', 'D'], macos: ['F11']}
        : {kind: 'custom', windows: ['Meta', 'L'], macos: ['Ctrl', 'Meta', 'Q']}};
}
export function shortcutRulesError(rules: ScopedShortcut[], hotkeys: Hotkey[], releaseKeys: string[], platform?: Platform): string | null {
    if (rules.length > MAX_SCOPED_SHORTCUTS) return tr('最多添加 5 组快捷键映射');
    const used = new Set([...hotkeys.filter(h => h.action !== 'lock_escape').map(h => canonical(h.keys)), canonical(releaseKeys)].filter(Boolean));
    for (const rule of rules) {
        if (!rule.name.trim()) return tr('请为映射设置组名');
        if (new TextEncoder().encode(rule.name).length > 256) return tr('组名过长');
        if (rule.enabled && !rule.keys.length) return tr('请设置触发快捷键');
        if (rule.scope === 'selected' && !rule.devices.length) return tr('请选择至少一台目标设备');
        if (rule.keys.length) {
            const key = canonical(rule.keys);
            if (platform === 'win' && key === canonical(['Meta', 'L'])) return tr('Win+L 保留用于锁定本机');
            if (used.has(key)) return tr('触发快捷键与其他快捷键重复');
            used.add(key);
        }
        if (rule.action.kind === 'custom' && !rule.action.windows.length && !rule.action.macos.length) return tr('请设置至少一种系统的执行快捷键');
    }
    return null;
}
const keyCaption = (keys: string[], platform: Platform) => keys.map(k => k === 'Meta' ? (platform === 'win' ? 'Win' : '⌘') : k === 'Ctrl' ? 'Ctrl' : k).join(' + ');

export function ScopedShortcuts({rules, hotkeys, releaseKeys, devices, platform, onSave, acceptRemote, onAcceptRemoteChange}: {
    rules: ScopedShortcut[]; hotkeys: Hotkey[]; releaseKeys: string[]; devices: ReadonlyArray<{device: string; name: string}>; platform: Platform;
    onSave: (rules: ScopedShortcut[]) => Promise<void>;
    acceptRemote: boolean; onAcceptRemoteChange: (enabled: boolean) => Promise<void>;
}) {
    const uid = useId();
    const [draft, setDraft] = useState(() => rules.map(editableShortcut));
    const [saved, setSaved] = useState(rules);
    const [expanded, setExpanded] = useState<string | null>(rules[0]?.id ?? null);
    const [saving, setSaving] = useState(false);
    const [error, setError] = useState<string | null>(null);
    const [acceptSaving, setAcceptSaving] = useState(false);
    const [acceptError, setAcceptError] = useState<string | null>(null);
    const changeAcceptRemote = async (enabled: boolean) => {
        setAcceptSaving(true); setAcceptError(null);
        try { await onAcceptRemoteChange(enabled); }
        catch { setAcceptError(tr('无法更改共享快捷动作接收设置')); }
        finally { setAcceptSaving(false); }
    };
    const incoming = JSON.stringify(rules);
    const previousIncoming = useRef(incoming);
    useEffect(() => {
        if (previousIncoming.current === incoming) return;
        previousIncoming.current = incoming;
        setDraft(rules.map(editableShortcut)); setSaved(rules); setError(null);
        setExpanded(current => rules.some(rule => rule.id === current) ? current : rules[0]?.id ?? null);
    }, [rules, incoming]);
    const change = (id: string, patch: Partial<ScopedShortcut>) => {
        setError(null); setDraft(list => list.map(rule => rule.id === id ? {...rule, ...patch} : rule));
    };
    const validation = shortcutRulesError(draft, hotkeys, releaseKeys, platform);
    const dirty = JSON.stringify(draft) !== JSON.stringify(saved);
    const save = async () => {
        if (validation) { setError(validation); return; }
        const next = draft.map(rule => ({...rule, name: rule.name.trim()}));
        setSaving(true); setError(null);
        try { await onSave(next); setDraft(next); setSaved(next); }
        catch { setError(tr('无法保存快捷动作')); }
        finally { setSaving(false); }
    };
    const add = () => {
        if (draft.length >= MAX_SCOPED_SHORTCUTS) return;
        const id = crypto.randomUUID();
        setDraft(list => [...list, {id, name: tr('新映射'), keys: [], enabled: false, scope: 'all', include_self: true, devices: [], action: {kind: 'custom', windows: [], macos: []}}]);
        setExpanded(id); setError(null);
    };
    const remove = (id: string) => {
        setDraft(list => list.filter(rule => rule.id !== id));
        if (expanded === id) setExpanded(draft.find(rule => rule.id !== id)?.id ?? null);
        setError(null);
    };
    return <div className="scoped-shortcuts" aria-busy={saving}>
      <div className="scoped-shortcuts__receive">
        <div className="scoped-shortcuts__receive-icon" aria-hidden="true"><Icon><path d="M10 3v10m-4-4 4 4 4-4M4 14v3h12v-3"/></Icon></div>
        <div className="scoped-shortcuts__receive-copy"><span>{tr('接受其他设备共享快捷动作')}</span><p>{tr('开启后，本机接受同组设备发来的快捷动作，无需配置相同规则。')}</p></div>
        <Switch aria-label={tr('接受其他设备共享快捷动作')} checked={acceptRemote} disabled={acceptSaving} onChange={enabled => { void changeAcceptRemote(enabled); }}/>
      </div>
      {acceptError && <p role="alert" className="scoped-shortcuts__error">{acceptError}</p>}
      <div className="scoped-shortcuts__list-heading">
        <div><h3>{tr('快捷键映射')}</h3><span>{tr('{0} / 5 组', String(draft.length))}</span></div>
        <Button size="sm" disabled={saving || draft.length >= MAX_SCOPED_SHORTCUTS} onClick={add}><Icon name="plus"/>{tr('添加映射')}</Button>
      </div>
      <p className="scoped-shortcuts__hint">{tr('触发键全部松开后，目标设备各自执行快捷键，指针位置保持不变。')}</p>
      {draft.length === 0 && <div className="scoped-shortcuts__empty"><Icon name="command"/><p>{tr('添加第一组映射，把常用快捷键一起发送到设备组。')}</p></div>}
      <div className="scoped-shortcuts__list">
      {draft.map((rule, index) => {
        const label = rule.name.trim() || tr('未命名映射');
        const action = editableShortcut(rule).action;
        if (action.kind !== 'custom') return null;
        const open = expanded === rule.id;
        const execKeys = platform === 'win' ? action.windows : action.macos;
        return <fieldset className="scoped-shortcuts__rule" data-enabled={rule.enabled || undefined} data-expanded={open || undefined} key={rule.id} disabled={saving} aria-labelledby={`${uid}-${rule.id}`}>
          <div className="scoped-shortcuts__header">
            <button type="button" className="scoped-shortcuts__expand ok-focusable" aria-label={tr('编辑「{0}」映射', label)} aria-expanded={open} aria-controls={`${uid}-${rule.id}-body`} onClick={() => setExpanded(open ? null : rule.id)}>
              <span className="scoped-shortcuts__number" aria-hidden="true">{String(index + 1).padStart(2, '0')}</span>
              <span className="scoped-shortcuts__summary"><span className="scoped-shortcuts__title" id={`${uid}-${rule.id}`} role="heading" aria-level={3}>{label}</span><span><span>{keyCaption(rule.keys, platform) || tr('未设置触发键')}</span><span aria-hidden="true">→</span><span>{keyCaption(execKeys, platform) || tr('未设置执行键')}</span></span></span>
              <Icon name="chevron-down"/>
            </button>
            <Switch aria-label={tr('启用「{0}」快捷键', label)} checked={rule.enabled} disabled={saving} onChange={enabled => change(rule.id, {enabled})}/>
          </div>
          <div className="scoped-shortcuts__body" id={`${uid}-${rule.id}-body`} hidden={!open}>
            <label className="scoped-shortcuts__name"><span>{tr('组名')}</span><Input aria-label={tr('组名')} maxLength={64} value={rule.name} onChange={name => change(rule.id, {name})}/></label>
            <div className="scoped-shortcuts__flow">
              <div className="scoped-shortcuts__key-panel"><h4>{tr('本机触发')}</h4><span>{tr('触发快捷键')}</span><ShortcutRecorder disabled={saving} keyboardOnly clearable platform={platform} label={`${label} ${tr('触发快捷键')}`} value={shortcutKeys(rule.keys)} onChange={value => change(rule.id, {keys: recordedKeys(value)})} onReject={setError}/></div>
              <span className="scoped-shortcuts__arrow" aria-hidden="true"><Icon><path d="M3 10h14m-5-5 5 5-5 5"/></Icon></span>
              <div className="scoped-shortcuts__key-panel"><h4>{tr('设备组执行')}</h4>{(['windows', 'macos'] as const).map(os => <div className="scoped-shortcuts__os" key={os}><span>{os === 'windows' ? 'Windows' : 'macOS'}</span><ShortcutRecorder disabled={saving} keyboardOnly clearable allowUnmodified platform={os === 'windows' ? 'win' : 'mac'} label={`${label} ${os === 'windows' ? 'Windows' : 'macOS'} ${tr('执行快捷键')}`} value={shortcutKeys(action[os])} onChange={value => change(rule.id, {action: {...action, [os]: recordedKeys(value)}})} onReject={setError}/></div>)}</div>
            </div>
            <p className="scoped-shortcuts__hint">{tr('可分别设置 Windows 和 macOS；未设置执行键的系统会跳过这组映射。')}</p>
            <div className="scoped-shortcuts__target-row">
              <label><span>{tr('作用范围')}</span><select aria-label={`${label} ${tr('作用范围')}`} value={rule.scope} onChange={event => change(rule.id, {scope: event.target.value as ShortcutScope})}><option value="current">{tr('指针所在设备')}</option><option value="all">{tr('全部可用设备')}</option><option value="selected">{tr('指定设备')}</option></select></label>
              <div><span>{tr('包含本机')}</span><Switch aria-label={`${label} ${tr('包含本机')}`} checked={rule.include_self} onChange={include_self => change(rule.id, {include_self})}/></div>
            </div>
            {rule.scope === 'selected' && <div className="scoped-shortcuts__targets">{[...devices, ...rule.devices.filter(id => !devices.some(d => d.device === id)).map(device => ({device, name: device}))].map(device => <label key={device.device}><input type="checkbox" checked={rule.devices.includes(device.device)} onChange={event => change(rule.id, {devices: event.target.checked ? [...rule.devices, device.device] : rule.devices.filter(id => id !== device.device)})}/>{device.name}</label>)}{devices.length === 0 && rule.devices.length === 0 && <span>{tr('连接设备后，可在这里选择目标设备。')}</span>}</div>}
            <div className="scoped-shortcuts__rule-footer"><Button size="sm" variant="ghost" onClick={() => remove(rule.id)} aria-label={tr('删除「{0}」映射', label)}>{tr('删除映射')}</Button></div>
          </div>
        </fieldset>;
      })}
      </div>
      {(error || validation) && <p role="alert" className="scoped-shortcuts__error">{error || validation}</p>}
      <div className="scoped-shortcuts__buttons"><span role="status">{dirty ? tr('更改尚未保存') : tr('已保存')}</span><div><Button size="sm" disabled={saving || !dirty} onClick={() => {setDraft(saved.map(editableShortcut)); setError(null); setExpanded(saved[0]?.id ?? null);}}>{tr('撤销更改')}</Button><Button size="sm" variant="accent" disabled={saving || !!validation || !dirty} onClick={() => { void save(); }}>{saving ? tr('正在保存…') : tr('保存映射')}</Button></div></div>
    </div>;
}
