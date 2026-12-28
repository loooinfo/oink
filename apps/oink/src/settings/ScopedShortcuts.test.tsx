// @vitest-environment jsdom
import { afterEach, beforeAll, beforeEach, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen, waitFor, within, act } from '@testing-library/react';
import { OinkProvider } from 'oink-ui';
import { ScopedShortcuts, DEFAULT_SCOPED_SHORTCUTS, shortcutRulesError } from './ScopedShortcuts';
import type { ScopedShortcut } from '../api/types';
import { setLanguage } from '../i18n';

const backend = vi.hoisted(() => ({ call: vi.fn().mockResolvedValue(null), onAgentEvent: vi.fn(), handler: undefined as ((e: any) => void) | undefined }));
vi.mock('../api/client', () => backend);
beforeAll(() => {
    Object.defineProperty(window, 'matchMedia', { value: () => ({ matches: true, addEventListener() {}, removeEventListener() {} }) });
    vi.stubGlobal('ResizeObserver', class { observe() {} unobserve() {} disconnect() {} });
});
beforeEach(() => { setLanguage('zh-Hans'); vi.clearAllMocks(); backend.onAgentEvent.mockImplementation(async handler => { backend.handler=handler; return () => { backend.handler=undefined; }; }); });
afterEach(cleanup);

const target = '02'.repeat(32);
function show(rules = structuredClone(DEFAULT_SCOPED_SHORTCUTS), onSave = vi.fn().mockResolvedValue(undefined)) {
    render(<OinkProvider defaultMotion="reduced"><ScopedShortcuts
        rules={rules} hotkeys={[]} releaseKeys={[]} devices={[{device:target,name:'办公电脑'}]}
        platform="win" onSave={onSave} acceptRemote onAcceptRemoteChange={vi.fn().mockResolvedValue(undefined)}/></OinkProvider>);
    return onSave;
}
async function record(label: string, event: Record<string, unknown>) {
    const button = screen.getByRole('button', { name: `${label}的快捷键` });
    expect(button.getAttribute('aria-disabled')).not.toBe('true');
    const admissions = () => backend.call.mock.calls.filter(([name,args])=>name==='record_scoped_shortcut' && args.active);
    const count = admissions().length;
    await act(async () => { fireEvent.click(button); });
    expect(button.getAttribute('aria-pressed')).toBe('true');
    expect(admissions()).toHaveLength(count + 1);
    const start = admissions().at(-1)!;
    expect(backend.handler).toEqual(expect.any(Function));
    const keys=[...(event.ctrlKey ? ['Ctrl'] : []),...(event.altKey ? ['Alt'] : []),...(event.shiftKey ? ['Shift'] : []),...(event.metaKey ? ['Meta'] : []),String(event.code).replace(/^Key|^Digit/,'')];
    await act(async () => { backend.handler!({type:'keyboard_shortcut_recorded',data:{token:start[1].token,keys}}); });
    expect(button.getAttribute('aria-pressed')).toBe('false');
}

async function saveMappings() {
    const button = screen.getByRole('button', {name:'保存映射'}) as HTMLButtonElement;
    expect(button.disabled).toBe(false);
    await act(async () => { fireEvent.click(button); });
    // Admission to onSave does not mean React has committed the saved state.
    await waitFor(() => {
        expect(screen.getByRole('status').textContent).toBe('已保存');
        expect(screen.getByRole('button', {name:'保存映射'}).closest('[aria-busy]')?.getAttribute('aria-busy')).toBe('false');
        expect(button.disabled).toBe(true);
    });
}

it('saves a selected-device rule with an editable trigger and local exclusion', async () => {
    const save = show();
    expect((screen.getByRole('switch', {name:'启用「显示桌面」快捷键'}) as HTMLInputElement).checked).toBe(false);
    fireEvent.change(screen.getByRole('combobox', {name:'显示桌面 作用范围'}), {target:{value:'selected'}});
    expect(screen.getByRole('alert').textContent).toContain('请选择至少一台目标设备');
    fireEvent.click(screen.getByRole('checkbox', {name:'办公电脑'}));
    fireEvent.click(screen.getByRole('switch', {name:'显示桌面 包含本机'}));
    fireEvent.click(screen.getByRole('switch', {name:'启用「显示桌面」快捷键'}));
    await record('显示桌面 触发快捷键', {key:'J',code:'KeyJ',ctrlKey:true,altKey:true});
    await saveMappings();
    expect(save).toHaveBeenCalledOnce();
    expect(save.mock.calls[0][0][0]).toMatchObject({scope:'selected',include_self:false,devices:[target],enabled:true,keys:['Ctrl','Alt','J']});
    expect(backend.call).toHaveBeenCalledWith('record_scoped_shortcut', expect.objectContaining({active:true}));
    expect(backend.call).toHaveBeenCalledWith('record_scoped_shortcut', expect.objectContaining({active:false}));
    expect(backend.onAgentEvent).toHaveBeenCalled();
});

it('records separate Windows and macOS execution chords, clears one platform and removes custom rules', async () => {
    const save = show();
    fireEvent.click(screen.getByRole('button', {name:'添加映射'}));
    fireEvent.change(screen.getByRole('textbox', {name:'组名'}), {target:{value:'切换窗口'}});
    await record('切换窗口 Windows 执行快捷键', {key:'Tab',code:'Tab',altKey:true});
    await record('切换窗口 macOS 执行快捷键', {key:'F11',code:'F11'});
    await record('切换窗口 触发快捷键', {key:'W',code:'KeyW',ctrlKey:true,altKey:true});
    await saveMappings();
    expect(save).toHaveBeenCalledOnce();
    expect(save.mock.calls[0][0][1].action).toEqual({kind:'custom',windows:['Alt','Tab'],macos:['F11']});
    await record('切换窗口 macOS 执行快捷键', {key:'Backspace',code:'Backspace'});
    await saveMappings();
    expect(save).toHaveBeenCalledTimes(2);
    expect(save.mock.calls[1][0][1].action.macos).toEqual([]);
    fireEvent.click(within(screen.getByRole('group', {name:'切换窗口'})).getByRole('button', {name:'删除「切换窗口」映射'}));
    await saveMappings();
    expect(save).toHaveBeenCalledTimes(3);
    expect(save.mock.calls[2][0]).toHaveLength(1);
});

it('keeps a failed save visible for retry', async () => {
    const save = vi.fn().mockRejectedValueOnce(new Error('offline')).mockResolvedValue(undefined);
    show(undefined, save);
    fireEvent.change(screen.getByRole('combobox', {name:'显示桌面 作用范围'}), {target:{value:'current'}});
    fireEvent.click(screen.getByRole('button', {name:'保存映射'}));
    expect((await screen.findByRole('alert')).textContent).toBe('无法保存快捷动作');
    fireEvent.click(screen.getByRole('button', {name:'保存映射'}));
    await waitFor(() => expect(save).toHaveBeenCalledTimes(2));
});

it('rejects duplicate triggers, existing hotkeys, missing targets and empty custom execution', () => {
    const rule = structuredClone(DEFAULT_SCOPED_SHORTCUTS[0]);
    expect(shortcutRulesError([rule,{...rule,id:'another'}],[],[])).toContain('重复');
    expect(shortcutRulesError([rule],[{action:'toggle_sharing',enabled:true,keys:rule.keys}],[])).toContain('重复');
    expect(shortcutRulesError([rule],[],rule.keys)).toContain('重复');
    expect(shortcutRulesError([{...rule,scope:'selected'}],[],[])).toContain('至少一台');
    const custom: ScopedShortcut = {...rule,action:{kind:'custom',windows:[],macos:[]}};
    expect(shortcutRulesError([custom],[],[])).toContain('至少一种系统');
});

it('preserves unsaved edits when an unrelated input snapshot recreates the same rules', () => {
    const props = {hotkeys:[],releaseKeys:[],devices:[],platform:'win' as const,onSave:vi.fn(),acceptRemote:true,onAcceptRemoteChange:vi.fn()};
    const view = (rules:ScopedShortcut[]) => <OinkProvider defaultMotion="reduced"><ScopedShortcuts {...props} rules={rules}/></OinkProvider>;
    const rendered = render(view(structuredClone(DEFAULT_SCOPED_SHORTCUTS)));
    fireEvent.change(screen.getByRole('combobox', {name:'显示桌面 作用范围'}), {target:{value:'current'}});
    rendered.rerender(view(structuredClone(DEFAULT_SCOPED_SHORTCUTS)));
    expect((screen.getByRole('combobox', {name:'显示桌面 作用范围'}) as HTMLSelectElement).value).toBe('current');
});

it('changes receiving immediately while preserving unsaved rules and reports failures for retry', async () => {
    const change = vi.fn().mockRejectedValueOnce(new Error('offline')).mockResolvedValue(undefined);
    const props = {rules:structuredClone(DEFAULT_SCOPED_SHORTCUTS),hotkeys:[],releaseKeys:[],devices:[],platform:'win' as const,onSave:vi.fn(),onAcceptRemoteChange:change};
    const view = (acceptRemote:boolean) => <OinkProvider defaultMotion="reduced"><ScopedShortcuts {...props} acceptRemote={acceptRemote}/></OinkProvider>;
    const rendered = render(view(true));
    const receiving = screen.getByRole('switch', {name:'接受其他设备共享快捷动作'}) as HTMLInputElement;
    expect(receiving.checked).toBe(true);
    fireEvent.change(screen.getByRole('combobox', {name:'显示桌面 作用范围'}), {target:{value:'current'}});
    fireEvent.click(receiving);
    expect((await screen.findByRole('alert')).textContent).toBe('无法更改共享快捷动作接收设置');
    expect(receiving.checked).toBe(true);
    fireEvent.click(receiving);
    await waitFor(() => expect(change).toHaveBeenCalledTimes(2));
    expect(change).toHaveBeenLastCalledWith(false);
    rendered.rerender(view(false));
    expect(receiving.checked).toBe(false);
    expect((screen.getByRole('combobox', {name:'显示桌面 作用范围'}) as HTMLSelectElement).value).toBe('current');
    expect(props.onSave).not.toHaveBeenCalled();
});

it('allows renaming and deleting the desktop example with no fixed presets', async () => {
    const save = show();
    expect(screen.queryByRole('group', {name:'锁定屏幕'})).toBeNull();
    fireEvent.change(screen.getByRole('textbox', {name:'组名'}), {target:{value:'桌面切换'}});
    await saveMappings();
    expect(save).toHaveBeenCalledOnce();
    expect(save.mock.calls[0][0][0]).toMatchObject({name:'桌面切换',action:{kind:'custom',windows:['Meta','D'],macos:['F11']}});
    fireEvent.click(screen.getByRole('button', {name:'删除「桌面切换」映射'}));
    await saveMappings();
    expect(save).toHaveBeenCalledTimes(2);
    expect(save.mock.calls[1][0]).toEqual([]);
});

it('limits the list to five mappings and restores capacity after deletion', () => {
    const rules = Array.from({length:5}, (_,i) => ({...structuredClone(DEFAULT_SCOPED_SHORTCUTS[0]),id:`rule-${i}`,name:`映射 ${i}`,keys:['Ctrl',`F${i+1}`]}));
    show(rules);
    expect((screen.getByRole('button', {name:'添加映射'}) as HTMLButtonElement).disabled).toBe(true);
    fireEvent.click(screen.getByRole('button', {name:'删除「映射 0」映射'}));
    expect((screen.getByRole('button', {name:'添加映射'}) as HTMLButtonElement).disabled).toBe(false);
    fireEvent.click(screen.getByRole('button', {name:'添加映射'}));
    expect((screen.getByRole('button', {name:'添加映射'}) as HTMLButtonElement).disabled).toBe(true);
    expect(screen.getAllByRole('group')).toHaveLength(5);
    expect(shortcutRulesError([...rules,{...rules[0],id:'sixth'}],[],[])).toContain('最多');
});

it('converts legacy presets to editable mappings and cancels rule edits independently of receiving', () => {
    show([{...structuredClone(DEFAULT_SCOPED_SHORTCUTS[0]),action:{kind:'show_desktop'}}]);
    expect(screen.getByRole('button', {name:'显示桌面 Windows 执行快捷键的快捷键'}).textContent).toContain('D');
    expect((screen.getByRole('button', {name:'保存映射'}) as HTMLButtonElement).disabled).toBe(false);
    fireEvent.change(screen.getByRole('textbox', {name:'组名'}), {target:{value:'修改中'}});
    fireEvent.click(screen.getByRole('button', {name:'撤销更改'}));
    expect((screen.getByRole('textbox', {name:'组名'}) as HTMLInputElement).value).toBe('显示桌面');
    expect((screen.getByRole('switch', {name:'接受其他设备共享快捷动作'}) as HTMLInputElement).checked).toBe(true);
});
