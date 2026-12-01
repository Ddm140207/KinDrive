import React, { useState, useRef, useEffect } from 'react';
import { invoke, Channel } from '@tauri-apps/api/core';
import { open, confirm } from '@tauri-apps/plugin-dialog';
import logoDark from './assets/logo.png';
import logoWhite from './assets/logo-white.png';

interface Message { role: 'user' | 'assistant' | 'system'; content: string; }
interface Attachment { name: string; path?: string; content?: string; }
interface Settings {
  model_file: string;
  extra_models: string[];
  provider_enabled: boolean;
  provider_base_url: string;
  provider_model: string;
  has_api_key: boolean;
}

const I = {
  plus: <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round"><path d="M12 5v14M5 12h14"/></svg>,
  search: <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round"><circle cx="11" cy="11" r="7.5"/><path d="m21 21-4.3-4.3"/></svg>,
  folder: <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round"><path d="M22 19a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h5l2 3h9a2 2 0 0 1 2 2z"/></svg>,
  chat: <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round"><path d="M21 15a2 2 0 0 1-2 2H7l-4 4V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2z"/></svg>,
  settings: <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round"><circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 0 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 0 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 0 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 0 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 0 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 0 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 0 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 0 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z"/></svg>,
  sun: <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round"><circle cx="12" cy="12" r="4.5"/><path d="M12 2v2M12 20v2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M2 12h2M20 12h2M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4"/></svg>,
  moon: <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round"><path d="M21 12.79A9 9 0 1 1 11.21 3 7 7 0 0 0 21 12.79z"/></svg>,
  send: <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round"><path d="M12 19V5M5 12l7-7 7 7"/></svg>,
  close: <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round"><path d="M18 6 6 18M6 6l12 12"/></svg>,
  chevron: <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round"><path d="m6 9 6 6 6-6"/></svg>,
  code: <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round"><polyline points="16 18 22 12 16 6"/><polyline points="8 6 2 12 8 18"/></svg>,
  bug: <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round"><rect x="8" y="6" width="8" height="14" rx="4"/><path d="M19 7l-3 2M5 7l3 2M19 19l-3-2M5 19l3-2M12 6V3M9 3h6"/></svg>,
  test: <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round"><path d="M9 2v6L4 20a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2L15 8V2"/><path d="M9 2h6"/></svg>,
  refactor: <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round"><path d="M3 12a9 9 0 0 1 9-9 9.75 9.75 0 0 1 6.74 2.74L21 8"/><path d="M21 3v5h-5"/><path d="M21 12a9 9 0 0 1-9 9 9.75 9.75 0 0 1-6.74-2.74L3 16"/><path d="M3 21v-5h5"/></svg>,
  docs: <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round"><path d="M4 19.5A2.5 2.5 0 0 1 6.5 17H20"/><path d="M6.5 2H20v20H6.5A2.5 2.5 0 0 1 4 19.5v-15A2.5 2.5 0 0 1 6.5 2z"/></svg>,
};

const QUICK_ACTIONS = [
  { title: 'Explain code', desc: 'Understand what a piece of code does', icon: I.code,
    prompt: 'Explain the following code in detail. Describe what it does, the key logic, potential bugs, and edge cases. Be concise but complete.\n\n```\n\n```' },
  { title: 'Write a function', desc: 'Generate code for a specific task', icon: I.plus,
    prompt: 'Write a clean, well-documented function that does the following. Include input validation, error handling, and a unit test.\n\nTask: ' },
  { title: 'Fix a bug', desc: 'Find and repair issues in your project', icon: I.bug,
    prompt: 'Find and fix the bug in the following code. Explain the root cause, the fix, and how to prevent it.\n\n```\n\n```\n\nError/behavior: ' },
  { title: 'Run tests', desc: 'Execute the test suite and analyze results', icon: I.test,
    prompt: 'Run the project test suite, then summarize failures with the likely cause and a suggested fix for each.' },
  { title: 'Refactor', desc: 'Improve structure without changing behavior', icon: I.refactor,
    prompt: 'Refactor the following code for readability, performance, and maintainability without changing its behavior. Show the diff and explain each change.\n\n```\n\n```' },
  { title: 'Write docs', desc: 'Generate documentation for your code', icon: I.docs,
    prompt: 'Write documentation for the following module. Include a summary, public API signatures, parameters, return values, and usage examples.\n\n```\n\n```' },
];

const TEXT_EXT = new Set(['txt','md','markdown','json','csv','tsv','rs','ts','tsx','js','jsx','py','go','java','c','cpp','cc','h','hpp','cs','rb','php','swift','kt','kts','html','htm','css','scss','less','yaml','yml','toml','xml','sql','sh','bash','bat','ps1','log','ini','cfg','env','gitignore','dockerfile']);

const EXTRACT_EXT = new Set(['pdf','xlsx','xls','ods','xlsb','docx']);

function isTextFile(name: string): boolean {
  const ext = name.split('.').pop()?.toLowerCase() || '';
  return TEXT_EXT.has(ext);
}

function isExtractable(name: string): boolean {
  const ext = name.split('.').pop()?.toLowerCase() || '';
  return EXTRACT_EXT.has(ext);
}

const OPENROUTER_MODELS = [
  'anthropic/claude-3.5-sonnet',
  'anthropic/claude-3.5-haiku',
  'openai/gpt-4o',
  'openai/gpt-4o-mini',
  'google/gemini-pro-1.5',
  'meta-llama/llama-3.1-70b-instruct',
  'deepseek/deepseek-coder',
  'qwen/qwen-2.5-coder-32b-instruct',
];

export default function App() {
  const [tab, setTab] = useState<'chat' | 'files' | 'settings'>('chat');
  const [theme, setTheme] = useState<'light' | 'dark'>('light');
  const [messages, setMessages] = useState<Message[]>([]);
  const [input, setInput] = useState('');
  const [running, setRunning] = useState(false);
  const [models, setModels] = useState<string[]>([]);
  const [selectedModel, setSelectedModel] = useState('');
  const [projects, setProjects] = useState<string[]>([]);
  const [activeProject, setActiveProject] = useState<string>('');
  const [recentChats, setRecentChats] = useState<string[]>([]);
  const [attachments, setAttachments] = useState<Attachment[]>([]);
  const [reasoning, setReasoning] = useState('Default');
  const [searchQuery, setSearchQuery] = useState('');
  const [filePath, setFilePath] = useState('');
  const [fileContent, setFileContent] = useState('');
  const [settings, setSettings] = useState<Settings | null>(null);
  const [apiKey, setApiKey] = useState('');
  const [baseUrl, setBaseUrl] = useState('https://openrouter.ai/api/v1');
  const [remoteModel, setRemoteModel] = useState('anthropic/claude-3.5-sonnet');
  const [providerEnabled, setProviderEnabled] = useState(false);
  const [savedMsg, setSavedMsg] = useState('');
  const [agentMode, setAgentMode] = useState(false);
  const [activity, setActivity] = useState<string[]>([]);
  const [activeTask, setActiveTask] = useState(false);
  const [booting, setBooting] = useState(true);
  const [firstRun, setFirstRun] = useState(false);
  const hasRun = useRef(false);
  const messagesEndRef = useRef<HTMLDivElement>(null);
  const textareaRef = useRef<HTMLTextAreaElement>(null);

  const logo = theme === 'dark' ? logoWhite : logoDark;

  useEffect(() => {
    document.documentElement.setAttribute('data-theme', theme);
  }, [theme]);

  useEffect(() => {
    const t = setTimeout(() => setBooting(false), 650);
    return () => clearTimeout(t);
  }, []);

  useEffect(() => {
    messagesEndRef.current?.scrollIntoView({ behavior: 'smooth' });
  }, [messages]);

  useEffect(() => {
    invoke<string[]>('list_models').then(ms => {
      setModels(ms);
      if (ms.length > 0 && !selectedModel) setSelectedModel(ms[0]);
    }).catch(() => {});
    invoke<Settings>('get_settings').then(s => {
      setSettings(s);
      setBaseUrl(s.provider_base_url || 'https://openrouter.ai/api/v1');
      setRemoteModel(s.provider_model || 'anthropic/claude-3.5-sonnet');
      setProviderEnabled(s.provider_enabled);
    }).catch(() => {});
    try {
      const r = localStorage.getItem('kd_recent');
      if (r) setRecentChats(JSON.parse(r));
      const p = localStorage.getItem('kd_projects');
      if (p) setProjects(JSON.parse(p));
      const ap = localStorage.getItem('kd_active_project');
      if (ap) setActiveProject(ap);
    } catch {}
  }, []);

  const saveRecent = (list: string[]) => {
    setRecentChats(list);
    try { localStorage.setItem('kd_recent', JSON.stringify(list)); } catch {}
  };

  const saveProjects = (list: string[]) => {
    setProjects(list);
    try { localStorage.setItem('kd_projects', JSON.stringify(list)); } catch {}
  };

  const sendMessage = async (override?: string) => {
    const text = (override ?? input).trim();
    if ((!text && attachments.length === 0) || running) return;
    const ctx = activeProject ? `\n\n[Project: ${activeProject}]` : '';
    const att = attachments.length
      ? attachments.map(a => a.content
          ? `\n\n--- File: ${a.name} ---\n${a.content.slice(0, 12000)}`
          : `\n\n[Attached (binary, cannot read as text): ${a.name}]`).join('')
      : '';
    const full = text + att + ctx;
    setInput('');
    setAttachments([]);
    setMessages(prev => [...prev, { role: 'user', content: full }]);
    if (text) saveRecent([text, ...recentChats.filter(c => c !== text)].slice(0, 30));
    setRunning(true);
    setActivity([]);
    if (!hasRun.current) { setFirstRun(true); hasRun.current = true; }
    try {
      if (agentMode) {
        setActiveTask(true);
        const chan = new Channel<string>();
        chan.onmessage = (msg) => {
          setActivity(prev => [...prev.slice(-200), msg]);
          if (msg === "Task completed." || msg.startsWith("Inference error")) {
            setActiveTask(false);
          }
        };
        const summary = await invoke<string>('run_task', {
          goal: full,
          project: activeProject || null,
          onEvent: chan,
        });
        setMessages(prev => [...prev, { role: 'assistant', content: summary }]);
        setActiveTask(false);
      } else {
        const reply = await invoke<string>('chat', { message: full });
        setMessages(prev => [...prev, { role: 'assistant', content: reply }]);
      }
    } catch (e) {
      setMessages(prev => [...prev, { role: 'system', content: `Error: ${e}` }]);
    } finally {
      setRunning(false);
      setFirstRun(false);
    }
  };

  const switchModel = async (model: string) => {
    try { await invoke('switch_model', { model }); setSelectedModel(model); }
    catch (e) { console.error(e); }
  };

  const newChat = () => { setMessages([]); setInput(''); setAttachments([]); setTab('chat'); };

  const attachFiles = async () => {
    try {
      const picked = await open({ multiple: true, directory: false }) as string | string[] | null;
      const paths: string[] = Array.isArray(picked) ? picked : typeof picked === 'string' ? [picked] : [];
      const items: Attachment[] = [];
      for (const p of paths) {
        const name = p.split(/[\\/]/).pop() || p;
        let content: string | undefined;
        const extractOnce = async (): Promise<string> => {
          if (isExtractable(name)) return await invoke<string>('extract_file', { path: p });
          if (isTextFile(name)) return await invoke<string>('read_attachment', { path: p });
          return `[Unsupported file type: ${name}]`;
        };
        try {
          content = await extractOnce();
        } catch (err) {
          const msg = String(err);
          if (msg.includes('OCR_MODELS_MISSING')) {
            const ok = await confirm(
              `"${name}" needs OCR (text recognition). Download the OCR models now (~20 MB)?`,
              { title: 'OCR models required', kind: 'warning' }
            );
            if (ok) {
              try {
                await invoke('download_ocr_models');
                content = await extractOnce();
              } catch (e2) {
                content = `[OCR download failed: ${e2}]`;
              }
            } else {
              content = `[OCR not installed for ${name}]`;
            }
          } else if (msg.includes('SCANNED_PDF')) {
            content = `[Scanned PDF "${name}": it has no text layer. OCR for PDF is not available yet.]`;
          } else {
            content = `[Could not extract ${name}: ${msg}]`;
          }
        }
        items.push({ name, path: p, content });
      }
      setAttachments(prev => [...prev, ...items]);
    } catch (e) { console.error(e); }
  };

  const openProject = async () => {
    try {
      const picked = await open({ directory: true, multiple: false }) as string | string[] | null;
      if (typeof picked === 'string') {
        const name = picked.split(/[\\/]/).filter(Boolean).pop() || picked;
        const next = projects.includes(name) ? projects : [name, ...projects];
        saveProjects(next);
        setActiveProject(picked);
        try { localStorage.setItem('kd_active_project', picked); } catch {}
        invoke('set_project_root', { path: picked }).catch(() => {});
        setInput(`Work in the project at ${picked}. `);
        textareaRef.current?.focus();
      }
    } catch (e) { console.error(e); }
  };

  const selectProject = (name: string) => {
    setActiveProject(name);
    try { localStorage.setItem('kd_active_project', name); } catch {}
  };

  const readFile = async () => {
    if (!filePath.trim()) return;
    try { setFileContent(await invoke<string>('read_file', { path: filePath.trim() })); }
    catch (e) { setFileContent(`Error: ${e}`); }
  };

  const saveProvider = async () => {
    try {
      await invoke('save_provider', {
        apiKey: apiKey || (settings?.has_api_key ? '__keep__' : ''),
        baseUrl,
        model: remoteModel,
        enabled: providerEnabled,
      });
      setSavedMsg('Saved');
      setTimeout(() => setSavedMsg(''), 2000);
      const s = await invoke<Settings>('get_settings');
      setSettings(s);
      setApiKey('');
    } catch (e) { setSavedMsg(`Error: ${e}`); }
  };

  const filteredRecent = recentChats.filter(c => c.toLowerCase().includes(searchQuery.toLowerCase()));
  const inProject = projects.find(p => activeProject.endsWith(p)) || '';

  if (booting) {
    return (
      <div className="splash">
        <img src={logo} alt="KinDrive" />
        <h1>KinDrive</h1>
        <p>Loading runtime…</p>
        <span className="splash-bar"><span /></span>
      </div>
    );
  }

  return (
    <div className="app">
      <aside className="sidebar">
        <div className="sidebar-head">
          <img src={logo} alt="KinDrive" />
          <span>KinDrive</span>
        </div>

        <nav className="sidebar-nav">
          <button className={`nav-btn ${messages.length === 0 && tab === 'chat' ? 'active' : ''}`} onClick={newChat}>
            {I.plus}<span>New Chat</span>
          </button>
          <button className="nav-btn" onClick={() => { setTab('chat'); (document.querySelector('.search-input') as HTMLInputElement)?.focus(); }}>
            {I.search}<span>Search</span>
          </button>
        </nav>

        <input
          className="search-input"
          value={searchQuery}
          onChange={e => setSearchQuery(e.target.value)}
          placeholder="Search conversations…"
        />

        <div className="nav-section">
          Projects
          <button className="nav-section-action" title="Open folder" onClick={openProject}>{I.plus}</button>
        </div>
        <nav className="sidebar-nav scroll">
          {projects.length === 0 && <div className="empty-hint">No projects. Open a folder with +.</div>}
          {projects.map(p => (
            <button key={p} className={`nav-btn ${inProject === p ? 'active' : ''}`} onClick={() => selectProject(p)}>
              {I.folder}<span>{p}</span>
            </button>
          ))}
        </nav>

        <div className="nav-section">
          Conversations
          {recentChats.length > 0 && (
            <button className="nav-section-action" title="Clear" onClick={() => saveRecent([])}>{I.close}</button>
          )}
        </div>
        <nav className="sidebar-nav scroll">
          {filteredRecent.length === 0 && <div className="empty-hint">{searchQuery ? 'No matches' : 'No conversations yet'}</div>}
          {filteredRecent.map((c, i) => (
            <button key={i} className="nav-btn" onClick={() => { setTab('chat'); setInput(c); }}>
              {I.chat}<span>{c.length > 24 ? c.slice(0, 24) + '…' : c}</span>
            </button>
          ))}
        </nav>

        <div className="sidebar-foot">
          <button className={`nav-btn ${tab === 'settings' ? 'active' : ''}`} onClick={() => setTab('settings')}>
            {I.settings}<span>Settings</span>
          </button>
          <button className="nav-btn" onClick={() => setTheme(theme === 'light' ? 'dark' : 'light')}>
            {theme === 'light' ? I.moon : I.sun}<span>{theme === 'light' ? 'Dark mode' : 'Light mode'}</span>
          </button>
        </div>
      </aside>

      <main className="main">
        {tab === 'chat' && (
          messages.length === 0 ? (
            <div className="hero">
              <h1>Hi, what's your plan for today?</h1>
              <div className="composer composer-hero">
                <textarea
                  ref={textareaRef}
                  value={input}
                  onChange={e => setInput(e.target.value)}
                  onKeyDown={e => { if (e.key === 'Enter' && !e.shiftKey) { e.preventDefault(); sendMessage(); } }}
                  placeholder="Send a message, attach files, or ask anything…"
                  rows={3}
                />
                {attachments.length > 0 && (
                  <div className="attachments">
                    {attachments.map((a, i) => (
                      <span key={i} className="attachment-chip">
                        {a.name}
                        <button onClick={() => setAttachments(prev => prev.filter((_, j) => j !== i))}>{I.close}</button>
                      </span>
                    ))}
                  </div>
                )}
                <div className="composer-bar">
                  <div className="composer-left">
                    <button className="icon-btn" title="Attach files" onClick={attachFiles}>{I.plus}</button>
                    <button className={`pill toggle ${agentMode ? 'on' : ''}`} onClick={() => setAgentMode(!agentMode)} title="Agent mode: run tools autonomously">Agent</button>
                    <div className="pill">
                      <span className="pill-dot" />
                      <select value={selectedModel} onChange={e => switchModel(e.target.value)}>
                        {models.map(m => <option key={m} value={m}>{shortModel(m)}</option>)}
                      </select>
                      {I.chevron}
                    </div>
                    <div className="pill hide-sm">
                      <select value={reasoning} onChange={e => setReasoning(e.target.value)}>
                        <option>Default</option><option>Low</option><option>High</option>
                      </select>
                      {I.chevron}
                    </div>
                  </div>
                  <button className="send-btn" disabled={running || (!input.trim() && attachments.length === 0)} onClick={() => sendMessage()}>
                    {running ? <span className="spinner" /> : I.send}
                  </button>
                </div>
                <button className="composer-hint" onClick={openProject}>
                  {I.folder} {activeProject ? `Working in ${inProject || activeProject}` : 'Work in a project'}
                </button>
              </div>
              <div className="quick-grid">
                {QUICK_ACTIONS.map(a => (
                  <button key={a.title} className="quick-card" onClick={() => { setInput(a.prompt); textareaRef.current?.focus(); }}>
                    <div className="quick-icon">{a.icon}</div>
                    <div>
                      <div className="quick-title">{a.title}</div>
                      <div className="quick-desc">{a.desc}</div>
                    </div>
                  </button>
                ))}
              </div>
            </div>
          ) : (
            <>
              <div className="chat-scroll">
                {messages.map((m, i) => (
                  <div key={i} className={`msg ${m.role}`}>
                    <div className="msg-avatar">{m.role === 'user' ? 'Y' : m.role === 'assistant' ? 'K' : '!'}</div>
                    <div className="msg-body">{m.content}</div>
                  </div>
                ))}
                {running && <div className="msg assistant"><div className="msg-avatar">K</div><div className="msg-body"><span className="spinner" /> {firstRun ? 'Loading model (first run can take a few seconds)…' : agentMode ? 'Working…' : 'Thinking…'}</div></div>}
                {agentMode && activity.length > 0 && (
                  <div className="activity-panel">
                    <div className="activity-title">{activeTask ? <span className="spinner" /> : null} Activity</div>
                    <div className="activity-list">
                      {activity.slice(-60).map((a, i) => (
                        <div key={i} className="activity-line">{a}</div>
                      ))}
                    </div>
                  </div>
                )}
                <div ref={messagesEndRef} />
              </div>
              <div className="composer-dock">
                <div className="composer composer-docked">
                  <textarea
                    value={input}
                    onChange={e => setInput(e.target.value)}
                    onKeyDown={e => { if (e.key === 'Enter' && !e.shiftKey) { e.preventDefault(); sendMessage(); } }}
                    placeholder="Send a message…"
                    rows={2}
                  />
                  {attachments.length > 0 && (
                    <div className="attachments">
                      {attachments.map((a, i) => (
                        <span key={i} className="attachment-chip">{a.name}<button onClick={() => setAttachments(prev => prev.filter((_, j) => j !== i))}>{I.close}</button></span>
                      ))}
                    </div>
                  )}
                  <div className="composer-bar">
                    <div className="composer-left">
                      <button className="icon-btn" title="Attach files" onClick={attachFiles}>{I.plus}</button>
                      <button className={`pill toggle ${agentMode ? 'on' : ''}`} onClick={() => setAgentMode(!agentMode)} title="Agent mode: run tools autonomously">Agent</button>
                      <div className="pill"><span className="pill-dot" /><select value={selectedModel} onChange={e => switchModel(e.target.value)}>{models.map(m => <option key={m} value={m}>{shortModel(m)}</option>)}</select>{I.chevron}</div>
                      <div className="pill hide-sm"><select value={reasoning} onChange={e => setReasoning(e.target.value)}><option>Default</option><option>Low</option><option>High</option></select>{I.chevron}</div>
                    </div>
                    <button className="send-btn" disabled={running || (!input.trim() && attachments.length === 0)} onClick={() => sendMessage()}>{running ? <span className="spinner" /> : I.send}</button>
                  </div>
                </div>
              </div>
            </>
          )
        )}

        {tab === 'files' && (
          <div className="page">
            <h2>Files</h2>
            <div className="page-row">
              <input value={filePath} onChange={e => setFilePath(e.target.value)} placeholder="File path…" />
              <button className="btn" onClick={readFile}>Read</button>
            </div>
            <textarea className="file-editor" value={fileContent} onChange={e => setFileContent(e.target.value)} />
          </div>
        )}

        {tab === 'settings' && (
          <div className="page">
            <h2>Settings</h2>

            <div className="settings-block">
              <div className="settings-block-title">Local model</div>
              <div className="settings-row">
                <div><div className="settings-label">Active model</div><div className="settings-sub">Runs on this machine via llama.cpp</div></div>
                <select className="select" value={selectedModel} onChange={e => switchModel(e.target.value)}>
                  {models.map(m => <option key={m} value={m}>{m}</option>)}
                </select>
              </div>
              <div className="settings-row">
                <div><div className="settings-label">Models directory</div><div className="settings-sub">Drop .gguf files in KinDriveData/models</div></div>
                <button className="btn" onClick={() => invoke<string[]>('list_models').then(setModels).catch(() => {})}>Refresh</button>
              </div>
            </div>

            <div className="settings-block">
              <div className="settings-block-title">Remote provider (OpenRouter)</div>
              <div className="settings-row">
                <div><div className="settings-label">Enabled</div><div className="settings-sub">Use remote models instead of the local one</div></div>
                <input type="checkbox" checked={providerEnabled} onChange={e => setProviderEnabled(e.target.checked)} />
              </div>
              <div className="settings-row col">
                <div className="settings-label">API key</div>
                <input className="text-input" type="password" value={apiKey} onChange={e => setApiKey(e.target.value)} placeholder={settings?.has_api_key ? '•••••••• (saved)' : 'sk-or-...'} />
              </div>
              <div className="settings-row col">
                <div className="settings-label">Base URL</div>
                <input className="text-input" value={baseUrl} onChange={e => setBaseUrl(e.target.value)} />
              </div>
              <div className="settings-row col">
                <div className="settings-label">Model</div>
                <select className="select" value={remoteModel} onChange={e => setRemoteModel(e.target.value)}>
                  {OPENROUTER_MODELS.map(m => <option key={m} value={m}>{m}</option>)}
                </select>
              </div>
              <div className="settings-actions">
                <button className="btn primary" onClick={saveProvider}>Save provider</button>
                {savedMsg && <span className="saved-msg">{savedMsg}</span>}
              </div>
            </div>

            <div className="settings-block">
              <div className="settings-block-title">Appearance</div>
              <div className="settings-row">
                <div><div className="settings-label">Theme</div><div className="settings-sub">Light or dark</div></div>
                <button className="btn" onClick={() => setTheme(theme === 'light' ? 'dark' : 'light')}>{theme === 'light' ? 'Dark' : 'Light'}</button>
              </div>
              <div className="settings-row">
                <div><div className="settings-label">Default reasoning</div><div className="settings-sub">Used when the model supports it</div></div>
                <select className="select" value={reasoning} onChange={e => setReasoning(e.target.value)}>
                  <option>Default</option><option>Low</option><option>High</option>
                </select>
              </div>
            </div>
          </div>
        )}
      </main>
    </div>
  );
}

function shortModel(m: string): string {
  if (m.toLowerCase().includes('qwen')) return 'Qwen Coder';
  if (m.toLowerCase().includes('nemotron')) return 'Nemotron Bolt';
  return m.replace(/\.gguf$/i, '').slice(0, 22);
}