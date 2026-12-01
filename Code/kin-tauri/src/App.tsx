import React, { useState, useRef, useEffect } from 'react';
import { invoke } from '@tauri-apps/api/core';
import logoDark from './assets/logo.png';
import logoWhite from './assets/logo-white.png';

interface Message {
  role: 'user' | 'assistant' | 'system';
  content: string;
}

// Simple inline SVG icons (no emojis)
const Icons = {
  newChat: <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round"><path d="M12 5v14M5 12h14"/></svg>,
  search: <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round"><circle cx="11" cy="11" r="8"/><path d="m21 21-4.3-4.3"/></svg>,
  folder: <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round"><path d="M22 19a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h5l2 3h9a2 2 0 0 1 2 2z"/></svg>,
  settings: <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round"><circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 0 1 0 2.83 2 2 0 0 1-2.83 0l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 0 1-2 2 2 2 0 0 1-2-2v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 0 1-2.83 0 2 2 0 0 1 0-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 0 1-2-2 2 2 0 0 1 2-2h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 0 1 0-2.83 2 2 0 0 1 2.83 0l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 0 1 2-2 2 2 0 0 1 2 2v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 0 1 2.83 0 2 2 0 0 1 0 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 0 1 2 2 2 2 0 0 1-2 2h-.09a1.65 1.65 0 0 0-1.51 1z"/></svg>,
  file: <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round"><path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z"/><polyline points="14 2 14 8 20 8"/></svg>,
  sun: <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round"><circle cx="12" cy="12" r="5"/><line x1="12" y1="1" x2="12" y2="3"/><line x1="12" y1="21" x2="12" y2="23"/><line x1="4.22" y1="4.22" x2="5.64" y2="5.64"/><line x1="18.36" y1="18.36" x2="19.78" y2="19.78"/><line x1="1" y1="12" x2="3" y2="12"/><line x1="21" y1="12" x2="23" y2="12"/><line x1="4.22" y1="19.78" x2="5.64" y2="18.36"/><line x1="18.36" y1="5.64" x2="19.78" y2="4.22"/></svg>,
  moon: <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round"><path d="M21 12.79A9 9 0 1 1 11.21 3 7 7 0 0 0 21 12.79z"/></svg>,
};

export default function App() {
  const [tab, setTab] = useState<'chat' | 'files' | 'settings'>('chat');
  const [theme, setTheme] = useState<'dark' | 'light'>('dark');
  const [messages, setMessages] = useState<Message[]>([]);
  const [input, setInput] = useState('');
  const [running, setRunning] = useState(false);
  const [models, setModels] = useState<string[]>([]);
  const [selectedModel, setSelectedModel] = useState('');
  const [filePath, setFilePath] = useState('');
  const [fileContent, setFileContent] = useState('');
  const messagesEndRef = useRef<HTMLDivElement>(null);

  const logo = theme === 'dark' ? logoWhite : logoDark;

  useEffect(() => {
    document.documentElement.setAttribute('data-theme', theme);
  }, [theme]);

  useEffect(() => {
    messagesEndRef.current?.scrollIntoView({ behavior: 'smooth' });
  }, [messages]);

  useEffect(() => {
    invoke<string[]>('list_models').then(setModels).catch(() => {});
  }, []);

  useEffect(() => {
    messagesEndRef.current?.scrollIntoView({ behavior: 'smooth' });
  }, [messages]);

  useEffect(() => {
    // Load available models
    invoke<string[]>('list_models').then(setModels).catch(() => {});
  }, []);

  const sendMessage = async () => {
    if (!input.trim() || running) return;
    const msg = input.trim();
    setInput('');
    setMessages(prev => [...prev, { role: 'user', content: msg }]);
    setRunning(true);
    try {
      const reply = await invoke<string>('chat', { message: msg });
      setMessages(prev => [...prev, { role: 'assistant', content: reply }]);
    } catch (e) {
      setMessages(prev => [...prev, { role: 'system', content: `Error: ${e}` }]);
    } finally {
      setRunning(false);
    }
  };

  const readFile = async () => {
    if (!filePath.trim()) return;
    try {
      const content = await invoke<string>('read_file', { path: filePath.trim() });
      setFileContent(content);
    } catch (e) {
      setFileContent(`Error: ${e}`);
    }
  };

  const switchModel = async (model: string) => {
    try {
      await invoke('switch_model', { model });
      setSelectedModel(model);
    } catch (e) {
      console.error(e);
    }
  };

  return (
    <div className="app">
      {/* Sidebar */}
      <div className="sidebar">
        <div className="sidebar-header">
          <img src={logo} alt="KinDrive" />
          <span>KinDrive</span>
        </div>
        <button className={`sidebar-btn ${tab === 'chat' ? 'active' : ''}`} onClick={() => setTab('chat')}>
          {Icons.newChat} New Chat
        </button>
        <button className={`sidebar-btn`} onClick={() => setTab('chat')}>
          {Icons.search} Search
        </button>
        <div className="sidebar-section">Projects</div>
        <button className="sidebar-btn" onClick={() => setTab('chat')}>
          {Icons.folder} Projects
        </button>
        <div className="sidebar-section">Recent</div>
        <div className="sidebar-section">Settings</div>
        <button className={`sidebar-btn ${tab === 'settings' ? 'active' : ''}`} onClick={() => setTab('settings')}>
          {Icons.settings} Settings
        </button>
        <button className={`sidebar-btn ${tab === 'files' ? 'active' : ''}`} onClick={() => setTab('files')}>
          {Icons.file} Files
        </button>
        <div style={{ marginTop: 'auto', padding: '8px 12px' }}>
          <button className="sidebar-btn" onClick={() => setTheme(theme === 'dark' ? 'light' : 'dark')}>
            {theme === 'dark' ? Icons.sun : Icons.moon} {theme === 'dark' ? 'Light mode' : 'Dark mode'}
          </button>
        </div>
      </div>

      {/* Main */}
      <div className="main">
        {tab === 'chat' && (
          <>
            <div className="chat-header">
              <h2>Chat</h2>
              <select className="model-selector" value={selectedModel} onChange={e => switchModel(e.target.value)}>
                <option value="">Select model...</option>
                {models.map(m => <option key={m} value={m}>{m}</option>)}
              </select>
            </div>
            <div className="chat-messages">
              {messages.length === 0 && (
                <div className="empty-state">
                  <img src={logo} alt="" className="logo" />
                  <p>Ask KinDrive anything</p>
                  <p style={{ fontSize: 12 }}>Local AI. Your Drive. Your Workspace.</p>
                </div>
              )}
              {messages.map((m, i) => (
                <div key={i} className={`message ${m.role}`}>
                  {m.content}
                </div>
              ))}
              {running && <div className="message assistant"><span className="spinner" /> Thinking...</div>}
              <div ref={messagesEndRef} />
            </div>
            <div className="chat-input">
              <input
                value={input}
                onChange={e => setInput(e.target.value)}
                onKeyDown={e => e.key === 'Enter' && sendMessage()}
                placeholder="Ask KinDrive..."
                disabled={running}
              />
              <button onClick={sendMessage} disabled={running || !input.trim()}>
                Send
              </button>
            </div>
          </>
        )}
        {tab === 'files' && (
          <div className="files-panel">
            <h2>Files</h2>
            <input value={filePath} onChange={e => setFilePath(e.target.value)} placeholder="File path..." />
            <button onClick={readFile}>Read</button>
            <textarea value={fileContent} onChange={e => setFileContent(e.target.value)} />
          </div>
        )}
        {tab === 'settings' && (
          <div className="settings-panel">
            <h3>Settings</h3>
            <div className="settings-row">
              <label>Model</label>
              <select value={selectedModel} onChange={e => switchModel(e.target.value)}>
                {models.map(m => <option key={m} value={m}>{m}</option>)}
              </select>
            </div>
            <div className="settings-row">
              <label>Status</label>
              <span>{running ? 'Running' : 'Ready'}</span>
            </div>
          </div>
        )}
      </div>
    </div>
  );
}