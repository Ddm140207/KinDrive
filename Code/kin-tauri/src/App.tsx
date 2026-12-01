import React, { useState, useRef, useEffect } from 'react';
import { invoke } from '@tauri-apps/api/core';
import logoDark from './assets/logo.png';
import logoWhite from './assets/logo-white.png';

interface Message {
  role: 'user' | 'assistant' | 'system';
  content: string;
}

interface Attachment {
  name: string;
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
  brain: <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round"><path d="M9.5 2A2.5 2.5 0 0 1 12 4.5v15a2.5 2.5 0 0 1-4.96.44 2.5 2.5 0 0 1-2.96-3.08 3 3 0 0 1-.34-5.58 2.5 2.5 0 0 1 1.32-4.24 2.5 2.5 0 0 1 1.98-3A2.5 2.5 0 0 1 9.5 2Z"/><path d="M14.5 2A2.5 2.5 0 0 0 12 4.5v15a2.5 2.5 0 0 0 4.96.44 2.5 2.5 0 0 0 2.96-3.08 3 3 0 0 0 .34-5.58 2.5 2.5 0 0 0-1.32-4.24 2.5 2.5 0 0 0-1.98-3A2.5 2.5 0 0 0 14.5 2Z"/></svg>,
  close: <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round"><path d="M18 6 6 18M6 6l12 12"/></svg>,
  chevron: <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round"><path d="m6 9 6 6 6-6"/></svg>,
};

const QUICK_ACTIONS = [
  { title: 'Explain code', desc: 'Understand what a piece of code does' },
  { title: 'Write a function', desc: 'Generate code for a specific task' },
  { title: 'Fix a bug', desc: 'Find and repair issues in your project' },
  { title: 'Run tests', desc: 'Execute the test suite and analyze results' },
  { title: 'Refactor', desc: 'Improve structure without changing behavior' },
  { title: 'Write docs', desc: 'Generate documentation for your code' },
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
  const [recentChats, setRecentChats] = useState<string[]>([]);
  const [attachments, setAttachments] = useState<Attachment[]>([]);
  const [mode, setMode] = useState('Balanced');
  const [reasoning, setReasoning] = useState('Auto');
  const [filePath, setFilePath] = useState('');
  const [fileContent, setFileContent] = useState('');
  const [searchQuery, setSearchQuery] = useState('');
  const messagesEndRef = useRef<HTMLDivElement>(null);
  const textareaRef = useRef<HTMLTextAreaElement>(null);
  const fileInputRef = useRef<HTMLInputElement>(null);

  const logo = theme === 'dark' ? logoWhite : logoDark;

  useEffect(() => {
    document.documentElement.setAttribute('data-theme', theme);
  }, [theme]);

  useEffect(() => {
    messagesEndRef.current?.scrollIntoView({ behavior: 'smooth' });
  }, [messages]);

  useEffect(() => {
    invoke<string[]>('list_models').then(ms => {
      setModels(ms);
      if (ms.length > 0 && !selectedModel) setSelectedModel(ms[0]);
    }).catch(() => {});
    invoke<string[]>('list_projects').then(setProjects).catch(() => {});
    try {
      const saved = localStorage.getItem('kd_recent');
      if (saved) setRecentChats(JSON.parse(saved));
    } catch {}
  }, []);

  const saveRecent = (list: string[]) => {
    setRecentChats(list);
    try { localStorage.setItem('kd_recent', JSON.stringify(list)); } catch {}
  };

  const sendMessage = async () => {
    const text = input.trim();
    if ((!text && attachments.length === 0) || running) return;
    const full = attachments.length
      ? `${text}\n\n[Attached: ${attachments.map(a => a.name).join(', ')}]`
      : text;
    setInput('');
    setAttachments([]);
    setMessages(prev => [...prev, { role: 'user', content: full }]);
    if (text) saveRecent([text, ...recentChats.filter(c => c !== text)].slice(0, 20));
    setRunning(true);
    try {
      const reply = await invoke<string>('chat', { message: full });
      setMessages(prev => [...prev, { role: 'assistant', content: reply }]);
    } catch (e) {
      setMessages(prev => [...prev, { role: 'system', content: `Error: ${e}` }]);
    } finally {
      setRunning(false);
    }
  };

  const switchModel = async (model: string) => {
    try {
      await invoke('switch_model', { model });
      setSelectedModel(model);
    } catch (e) { console.error(e); }
  };

  const newChat = () => {
    setMessages([]);
    setInput('');
    setAttachments([]);
    setTab('chat');
  };

  const handleAttach = (e: React.ChangeEvent<HTMLInputElement>) => {
    const files = e.target.files;
    if (!files) return;
    const next: Attachment[] = [];
    for (let i = 0; i < files.length; i++) next.push({ name: files[i].name });
    setAttachments(prev => [...prev, ...next]);
    e.target.value = '';
  };

  const readFile = async () => {
    if (!filePath.trim()) return;
    try {
      const content = await invoke<string>('read_file', { path: filePath.trim() });
      setFileContent(content);
    } catch (e) { setFileContent(`Error: ${e}`); }
  };

  const filteredRecent = recentChats.filter(c => c.toLowerCase().includes(searchQuery.toLowerCase()));

  const Composer = ({ hero }: { hero: boolean }) => (
    <div className={`composer ${hero ? 'composer-hero' : 'composer-docked'}`}>
      <textarea
        ref={textareaRef}
        value={input}
        onChange={e => setInput(e.target.value)}
        onKeyDown={e => {
          if (e.key === 'Enter' && !e.shiftKey) { e.preventDefault(); sendMessage(); }
        }}
        placeholder="Send a message, attach files, or ask anything..."
        rows={hero ? 3 : 2}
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
          <input ref={fileInputRef} type="file" multiple hidden onChange={handleAttach} />
          <button className="icon-btn" title="Attach file" onClick={() => fileInputRef.current?.click()}>{I.plus}</button>
          <div className="pill">
            <span className="pill-dot" />
            <select value={selectedModel} onChange={e => switchModel(e.target.value)}>
              {models.map(m => <option key={m} value={m}>{shortModel(m)}</option>)}
            </select>
            {I.chevron}
          </div>
          <div className="pill">
            {I.brain}
            <select value={mode} onChange={e => setMode(e.target.value)}>
              <option>Fast</option>
              <option>Balanced</option>
              <option>Deep</option>
            </select>
            {I.chevron}
          </div>
          <div className="pill hide-sm">
            <select value={reasoning} onChange={e => setReasoning(e.target.value)}>
              <option>Auto</option>
              <option>Low</option>
              <option>High</option>
            </select>
            {I.chevron}
          </div>
        </div>
        <button className="send-btn" disabled={running || (!input.trim() && attachments.length === 0)} onClick={sendMessage}>
          {running ? <span className="spinner" /> : I.send}
        </button>
      </div>
      <div className="composer-hint">{I.folder} Work in a project</div>
    </div>
  );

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
          <button className="nav-btn" onClick={() => { setTab('chat'); setSearchQuery(''); }}>
            {I.search}<span>Search</span>
          </button>
        </nav>

        {searchQuery !== '' && <input className="search-input" value={searchQuery} onChange={e => setSearchQuery(e.target.value)} placeholder="Search conversations..." />}

        <div className="nav-section">Projects</div>
        <nav className="sidebar-nav scroll">
          {projects.length === 0 && <div className="empty-hint">No projects yet</div>}
          {projects.map(p => (
            <button key={p} className="nav-btn" onClick={() => { setTab('chat'); setInput(`Work in project ${p}: `); }}>
              {I.folder}<span>{p}</span>
            </button>
          ))}
        </nav>

        <div className="nav-section">
          Conversations
          {recentChats.length > 0 && (
            <button className="nav-section-action" title="Search" onClick={() => setSearchQuery(searchQuery === '' ? ' ' : '')}>{I.search}</button>
          )}
        </div>
        <nav className="sidebar-nav scroll">
          {filteredRecent.length === 0 && <div className="empty-hint">No conversations yet</div>}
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
              <Composer hero />
              <div className="quick-grid">
                {QUICK_ACTIONS.map(a => (
                  <button key={a.title} className="quick-card" onClick={() => { setInput(a.title + ': '); textareaRef.current?.focus(); }}>
                    <div className="quick-icon">{I.chat}</div>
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
                {running && (
                  <div className="msg assistant">
                    <div className="msg-avatar">K</div>
                    <div className="msg-body"><span className="spinner" /> Thinking…</div>
                  </div>
                )}
                <div ref={messagesEndRef} />
              </div>
              <div className="composer-dock"><Composer hero={false} /></div>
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
            <div className="settings-row">
              <div><div className="settings-label">Model</div><div className="settings-sub">Active local model</div></div>
              <select className="select" value={selectedModel} onChange={e => switchModel(e.target.value)}>
                {models.map(m => <option key={m} value={m}>{m}</option>)}
              </select>
            </div>
            <div className="settings-row">
              <div><div className="settings-label">Theme</div><div className="settings-sub">Appearance</div></div>
              <button className="btn" onClick={() => setTheme(theme === 'light' ? 'dark' : 'light')}>{theme === 'light' ? 'Dark' : 'Light'}</button>
            </div>
            <div className="settings-row">
              <div><div className="settings-label">Reasoning</div><div className="settings-sub">Default reasoning level</div></div>
              <select className="select" value={reasoning} onChange={e => setReasoning(e.target.value)}>
                <option>Auto</option><option>Low</option><option>High</option>
              </select>
            </div>
            <div className="settings-row">
              <div><div className="settings-label">Status</div><div className="settings-sub">Runtime</div></div>
              <span className="badge">{running ? 'Running' : 'Ready'}</span>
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