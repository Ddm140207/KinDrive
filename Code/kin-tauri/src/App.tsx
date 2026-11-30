import React, { useState, useRef, useEffect } from 'react';
import { invoke } from '@tauri-apps/api/core';
import logo from './assets/logo.png';

interface Message {
  role: 'user' | 'assistant' | 'system';
  content: string;
}

export default function App() {
  const [tab, setTab] = useState<'chat' | 'files' | 'settings'>('chat');
  const [messages, setMessages] = useState<Message[]>([]);
  const [input, setInput] = useState('');
  const [running, setRunning] = useState(false);
  const [models, setModels] = useState<string[]>([]);
  const [selectedModel, setSelectedModel] = useState('');
  const [filePath, setFilePath] = useState('');
  const [fileContent, setFileContent] = useState('');
  const messagesEndRef = useRef<HTMLDivElement>(null);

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
          💬 New Chat
        </button>
        <button className={`sidebar-btn ${tab === 'chat' ? '' : ''}`} onClick={() => setTab('chat')}>
          🔍 Search
        </button>
        <div className="sidebar-section">Projects</div>
        <button className="sidebar-btn" onClick={() => setTab('chat')}>
          📁 Projects
        </button>
        <div className="sidebar-section">Recent</div>
        <div className="sidebar-section">Settings</div>
        <button className={`sidebar-btn ${tab === 'settings' ? 'active' : ''}`} onClick={() => setTab('settings')}>
          ⚙️ Settings
        </button>
        <button className={`sidebar-btn ${tab === 'files' ? 'active' : ''}`} onClick={() => setTab('files')}>
          📄 Files
        </button>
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