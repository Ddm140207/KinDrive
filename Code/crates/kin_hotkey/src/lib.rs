//! Global hotkey registration (Ctrl+K / Cmd+K).

use global_hotkey::{hotkey::{HotKey, Modifiers, Code}, GlobalHotKeyManager, HotKeyState, GlobalHotKeyEvent};
use kin_core::KinResult;
use std::sync::mpsc;


pub struct HotkeyManager {
    #[allow(dead_code)]
    manager: GlobalHotKeyManager,
    id: u32,
    rx: mpsc::Receiver<()>,
}

impl HotkeyManager {
    pub fn register() -> KinResult<Self> {
        let manager = GlobalHotKeyManager::new().map_err(|e| kin_core::KinError::Platform(e.to_string()))?;
        let modifiers = if cfg!(target_os = "macos") {
            Modifiers::SUPER
        } else {
            Modifiers::CONTROL
        };
        let hotkey = HotKey::new(Some(modifiers), Code::KeyK);
        manager.register(hotkey).map_err(|e| kin_core::KinError::Platform(e.to_string()))?;
        let id = hotkey.id();
        let (tx, rx) = mpsc::channel();
        // Spawn listener thread
        std::thread::spawn(move || {
            loop {
                if let Ok(event) = GlobalHotKeyEvent::receiver().recv() {
                    if event.id == id && event.state == HotKeyState::Pressed {
                        let _ = tx.send(());
                    }
                }
            }
        });
        Ok(Self { manager, id, rx })
    }

    /// Non-blocking check for a hotkey press.
    pub fn try_recv(&self) -> bool {
        self.rx.try_recv().is_ok()
    }

    /// Blocking wait.
    pub fn recv(&self) -> KinResult<()> {
        self.rx.recv().map_err(|_| kin_core::KinError::Other("hotkey channel closed".into()))
    }

    pub fn id(&self) -> u32 {
        self.id
    }
}
