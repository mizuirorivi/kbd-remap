import { useState, useEffect } from "react";
import { invoke } from "@tauri-apps/api/core";
import { WebviewWindow } from "@tauri-apps/api/webviewWindow";
import { KeyboardLayout } from "./KeyboardLayout";
import "./App.css";

interface KeyInfo {
  scan_code: number;
  key_code: number;
  row: number;
  col: number;
  physical_x: number;
  physical_y: number;
  width: number;
  height: number;
  label: string;
}

interface KeyboardLayoutData {
  keys: KeyInfo[];
  total_width: number;
  total_height: number;
  keyboard_type: string;
}

type PhysicalLayoutKind = "Ansi" | "Iso" | "Jis" | "Unknown";

interface LayoutDetection {
  kind: PhysicalLayoutKind;
  confidence: number;
  evidence: string[];
  method: string;
}

interface PhysicalButton {
  usage_id: number;
  name: string;
  is_present: boolean;
  last_seen?: number;
  press_count: number;
  is_known: boolean;
  hex_id: string;
}

interface ActualKeyboardStructure {
  device_id: string;
  detected_buttons: PhysicalButton[];
  total_buttons: number;
  discovery_method: string;
  confidence: number;
}

interface Keyboard {
  id: string;
  name: string;
  vendor_id: number;
  product_id: number;
  layout?: KeyboardLayoutData;
  physical_layout?: PhysicalLayoutKind;
  layout_detection?: LayoutDetection;
  actual_structure?: ActualKeyboardStructure;
}

function App() {
  const [keyboards, setKeyboards] = useState<Keyboard[]>([]);
  const [selectedKeyboard, setSelectedKeyboard] = useState<Keyboard | null>(null);

  useEffect(() => {
    loadKeyboards();
  }, []);

  useEffect(() => {
    if (keyboards.length > 0 && !selectedKeyboard) {
      setSelectedKeyboard(keyboards[0]);
    }
  }, [keyboards, selectedKeyboard]);

  // Auto-fetch detected buttons for the selected keyboard
  useEffect(() => {
    if (!selectedKeyboard) return;
    refreshDetectedButtons(selectedKeyboard).catch((e) => console.warn('Auto refresh failed', e));
  }, [selectedKeyboard?.id]);

  async function loadKeyboards() {
    try {
      const keyboardList = await invoke<Keyboard[]>("get_keyboards");
      setKeyboards(keyboardList);
    } catch (error) {
      console.error("Failed to load keyboards:", error);
    }
  }


  async function refreshDetectedButtons(keyboard: Keyboard) {
    try {
      const structure = await invoke<ActualKeyboardStructure>("get_detected_buttons", { deviceId: keyboard.id });
      logKnownUnknown(structure, keyboard.name);
      setKeyboards((prev) => prev.map((kb) => kb.id === keyboard.id ? { ...kb, actual_structure: structure } : kb));
    } catch (error) {
      console.error("Failed to refresh detected buttons:", error);
    }
  }

  function logKnownUnknown(structure: ActualKeyboardStructure, keyboardName: string) {
    const known = structure.detected_buttons.filter(b => b.is_known);
    const unknown = structure.detected_buttons.filter(b => !b.is_known);
    console.group(`Detected buttons for ${keyboardName}`);
    console.log(`Known (${known.length})`);
    console.table(known.map(b => ({ name: b.name, hex: b.hex_id, presses: b.press_count })));
    console.log(`Unknown (${unknown.length})`);
    console.table(unknown.map(b => ({ name: b.name, hex: b.hex_id, presses: b.press_count })));
    console.groupEnd();
  }
  
  async function handleShowDetectedKeys() {
    if (!selectedKeyboard?.layout_detection?.evidence) return;

    const evidence = selectedKeyboard.layout_detection.evidence;
    const title = `Detected Keys for ${selectedKeyboard.name}`;


    const label = `keys_${selectedKeyboard.id.replace(/[^a-zA-Z0-9]/g, '_')}`;
    const existing = await WebviewWindow.getByLabel(label);
    if (existing) {
      await existing.show();
      await existing.setFocus();
      return;
    }
    const url = `keys.html?title=${encodeURIComponent(title)}&evidence=${encodeURIComponent(JSON.stringify(evidence))}`;
    const webview = new WebviewWindow(label , {
      title,
      width: 600,
      height: 800,
      url,
    });

    webview.once('tauri://created', () => { console.log('Key list window created'); });
    webview.once('tauri://error', (e) => { console.error('Failed to create key list window:', e); });
  }

  function getPhysicalLayoutName(layout?: PhysicalLayoutKind): string {
    if (!layout) return 'Unknown';
    return layout;
  }

  return (
    <div className="app-layout">
      <main className="main-content">
        <KeyboardLayout 
          selectedKeyboard={selectedKeyboard ? {
            id: selectedKeyboard.id,
            name: selectedKeyboard.name,
            layout: selectedKeyboard.layout,
            actual_structure: selectedKeyboard.actual_structure,
            layout_detection: selectedKeyboard.layout_detection
          } : undefined}
        />
  
        <button 
          className="show-keys-btn"
          onClick={handleShowDetectedKeys}
          disabled={!selectedKeyboard?.layout_detection?.evidence?.length}
          title="Show all detected special keys in a new window"
        >
          検出キー一覧{selectedKeyboard?.layout_detection?.evidence?.length ? ` (${selectedKeyboard.layout_detection.evidence.length})` : ''}
        </button>
      </main>
      
      <aside className="sidebar">
        <h2>接続されたキーボード</h2>
        <div className="keyboard-list">
          {keyboards.length === 0 ? (
            <p className="no-keyboards">キーボードが見つかりません</p>
          ) : (
            keyboards.map((keyboard) => (
              <div 
                key={keyboard.id} 
                className={`keyboard-item ${selectedKeyboard?.id === keyboard.id ? 'selected' : ''}`}
                onClick={() => setSelectedKeyboard(keyboard)}
              >
                <div className="keyboard-name">{keyboard.name}</div>
                <div className="keyboard-details">
                  <span>VID: {keyboard.vendor_id.toString(16).toUpperCase()}</span>
                  <span>PID: {keyboard.product_id.toString(16).toUpperCase()}</span>
                  {keyboard.layout_detection && (
                    <div className="layout-info">
                      <span className="physical-layout">
                        物理: {getPhysicalLayoutName(keyboard.layout_detection.kind)}
                      </span>
                      <span className="confidence">
                        確度: {Math.round(keyboard.layout_detection.confidence * 100)}%
                      </span>
                    </div>
                  )}
                </div>
              </div>
            ))
          )}
        </div>
        <button onClick={loadKeyboards} className="refresh-btn">
          更新
        </button>
      </aside>
    </div>
  );
}

export default App;
