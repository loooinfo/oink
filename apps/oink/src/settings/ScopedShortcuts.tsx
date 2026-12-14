import { useEffect, useId, useRef, useState } from 'react';
import { Button, Input, Switch } from 'oink-ui';
import { tr } from '../i18n';
import type { Hotkey, ScopedShortcut, ShortcutScope } from '../api/types';
import type { Platform } from '../window/DesktopWindow';
import { ShortcutRecorder } from './Shortcuts';

export const DEFAULT_SCOPED_SHORTCUTS: ScopedShortcut[] = [
    {id:'show-desktop',name:'显示桌面',keys:['Ctrl','Alt','Shift','D'],enabled:false,scope:'all',include_self:true,devices:[],action:{kind:'show_desktop'}},
    {id:'lock-screen',name:'锁定屏幕',keys:['Ctrl','Alt','Shift','K'],enabled:false,scope:'all',include_self:true,devices:[],action:{kind:'lock_screen'}},
];
export const shortcutKeys = (keys:string[]) => keys.map(k=>k==='Ctrl'?'Control':k).join('+');
export const recordedKeys = (value:string) => value.split('+').filter(Boolean).map(k=>k==='Control'?'Ctrl':k);
const canonical = (keys:string[]) => keys.map(k=>k==='Control'?'Ctrl':k).sort().join('+');

export function shortcutRulesError(rules:ScopedShortcut[],hotkeys:Hotkey[],releaseKeys:string[],platform?:Platform):string|null {
    const used=new Set([...hotkeys.filter(h=>h.action!=='lock_escape').map(h=>canonical(h.keys)),canonical(releaseKeys)].filter(Boolean));
    for(const rule of rules) {
        if(rule.enabled && !rule.keys.length) return tr('请设置触发快捷键');
        if(rule.scope==='selected' && !rule.devices.length) return tr('请选择至少一台目标设备');
        if(rule.keys.length) {
            const key=canonical(rule.keys);
            if(platform==='win' && key===canonical(['Meta','L'])) return tr('Win+L 保留用于锁定本机');
            if(used.has(key)) return tr('触发快捷键与其他快捷键重复');
            used.add(key);
        }
        if(rule.action.kind==='custom' && !rule.action.windows.length && !rule.action.macos.length) return tr('请设置至少一种系统的执行快捷键');
    }
    return null;
}

export function ScopedShortcuts({rules,hotkeys,releaseKeys,devices,platform,onSave,acceptRemote,onAcceptRemoteChange}:{
    rules:ScopedShortcut[];hotkeys:Hotkey[];releaseKeys:string[];devices:ReadonlyArray<{device:string;name:string}>;platform:Platform;
    onSave:(rules:ScopedShortcut[])=>Promise<void>;
    acceptRemote:boolean;onAcceptRemoteChange:(enabled:boolean)=>Promise<void>;
}) {
    const uid=useId();
    const [draft,setDraft]=useState(rules);
    const [saved,setSaved]=useState(rules);
    const [saving,setSaving]=useState(false);
    const [error,setError]=useState<string|null>(null);
    const [acceptSaving,setAcceptSaving]=useState(false);
    const [acceptError,setAcceptError]=useState<string|null>(null);
    const changeAcceptRemote=async(enabled:boolean)=>{
        setAcceptSaving(true);setAcceptError(null);
        try {await onAcceptRemoteChange(enabled);} catch {setAcceptError(tr('无法更改共享快捷动作接收设置'));} finally {setAcceptSaving(false);}
    };
    const incoming=JSON.stringify(rules);
    const previousIncoming=useRef(incoming);
    useEffect(()=>{
        if(previousIncoming.current===incoming) return;
        previousIncoming.current=incoming;
        setDraft(rules);setSaved(rules);setError(null);
    },[rules,incoming]);
    const change=(id:string,patch:Partial<ScopedShortcut>)=>{setError(null);setDraft(list=>list.map(rule=>rule.id===id?{...rule,...patch}:rule));};
    const validation=shortcutRulesError(draft,hotkeys,releaseKeys,platform);
    const save=async()=>{
        if(validation) {setError(validation);return;}
        setSaving(true);setError(null);
        try {await onSave(draft);setSaved(draft);} catch {setError(tr('无法保存快捷动作'));} finally {setSaving(false);}
    };
    return <div className="scoped-shortcuts">
      <div className="scoped-shortcuts__receive">
        <div><span>{tr('接受其他设备共享快捷动作')}</span><p>{tr('开启后，本机接受同组设备发来的快捷动作，无需配置相同规则。')}</p></div>
        <Switch aria-label={tr('接受其他设备共享快捷动作')} checked={acceptRemote} disabled={acceptSaving} onChange={enabled=>{void changeAcceptRemote(enabled);}}/>
      </div>
      {acceptError && <p role="alert" className="setp__sc-err">{acceptError}</p>}
      <p className="setp__note">{tr('在所选设备上各自执行动作；触发键全部松开后执行，不改变指针位置。')}</p>
      {draft.map(rule=>{
        const label=rule.action.kind==='show_desktop'?tr('显示桌面'):rule.action.kind==='lock_screen'?tr('锁定屏幕'):rule.name;
        return <fieldset className="scoped-shortcuts__rule" key={rule.id} disabled={saving} aria-labelledby={`${uid}-${rule.id}`}>
          <div className="scoped-shortcuts__header">
            <h3 id={`${uid}-${rule.id}`}>{label}</h3>
            <Switch aria-label={tr('启用「{0}」快捷键',label)} checked={rule.enabled} disabled={saving} onChange={enabled=>change(rule.id,{enabled})}/>
          </div>
          <div className="scoped-shortcuts__body">
          {rule.action.kind==='custom' && <label>{tr('动作名称')}<Input aria-label={tr('动作名称')} value={rule.name} onChange={name=>change(rule.id,{name})}/></label>}
          <div className="scoped-shortcuts__line"><span>{tr('触发快捷键')}</span><ShortcutRecorder disabled={saving} keyboardOnly clearable platform={platform} label={`${label} ${tr('触发快捷键')}`} value={shortcutKeys(rule.keys)} onChange={value=>change(rule.id,{keys:recordedKeys(value)})} onReject={setError}/></div>
          <label>{tr('作用范围')}<select aria-label={`${label} ${tr('作用范围')}`} value={rule.scope} onChange={event=>change(rule.id,{scope:event.target.value as ShortcutScope})}>
            <option value="current">{tr('指针所在设备')}</option><option value="all">{tr('全部可用设备')}</option><option value="selected">{tr('指定设备')}</option>
          </select></label>
          <div className="scoped-shortcuts__line"><span>{tr('包含本机')}</span><Switch aria-label={`${label} ${tr('包含本机')}`} checked={rule.include_self} onChange={include_self=>change(rule.id,{include_self})}/></div>
          {rule.scope==='selected' && <div className="scoped-shortcuts__targets">{[...devices,...rule.devices.filter(id=>!devices.some(d=>d.device===id)).map(device=>({device,name:device}))].map(device=><label key={device.device}><input type="checkbox" checked={rule.devices.includes(device.device)} onChange={event=>change(rule.id,{devices:event.target.checked?[...rule.devices,device.device]:rule.devices.filter(id=>id!==device.device)})}/>{device.name}</label>)}</div>}
          {rule.action.kind==='custom' && (['windows','macos'] as const).map(os=><div className="scoped-shortcuts__line" key={os}><span>{os==='windows'?'Windows':'macOS'}</span><ShortcutRecorder disabled={saving} keyboardOnly clearable allowUnmodified platform={os==='windows'?'win':'mac'} label={`${label} ${os==='windows'?'Windows':'macOS'} ${tr('执行快捷键')}`} value={shortcutKeys(rule.action.kind==='custom'?rule.action[os]:[])} onChange={value=>{if(rule.action.kind==='custom')change(rule.id,{action:{...rule.action,[os]:recordedKeys(value)}});}} onReject={setError}/></div>)}
          {rule.action.kind==='custom' && <Button size="sm" onClick={()=>setDraft(list=>list.filter(item=>item.id!==rule.id))}>{tr('删除')}</Button>}
          </div>
        </fieldset>;
      })}
      {(error || validation) && <p role="alert" className="setp__sc-err">{error || validation}</p>}
      <div className="scoped-shortcuts__buttons"><Button size="sm" disabled={saving || draft.length>=32} onClick={()=>setDraft(list=>[...list,{id:crypto.randomUUID(),name:tr('自定义快捷键'),keys:[],enabled:false,scope:'all',include_self:true,devices:[],action:{kind:'custom',windows:[],macos:[]}}])}>{tr('添加自定义快捷键')}</Button>
      <Button size="sm" disabled={saving || !!validation || JSON.stringify(draft)===JSON.stringify(saved)} onClick={()=>{void save();}}>{saving?tr('正在保存…'):tr('保存快捷动作')}</Button></div>
    </div>;
}
