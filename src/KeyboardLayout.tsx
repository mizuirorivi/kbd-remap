import React, { useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import './KeyboardLayout.css';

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

interface KeyboardLayoutProps {
  selectedKeyboard?: {
    id: string;
    name: string;
    layout?: KeyboardLayoutData;
    actual_structure?: ActualKeyboardStructure;
    layout_detection?: LayoutDetection;
  };
}


interface LayoutDetection {
  evidence: string[];
  kind?: string;
  confidence?: number;
  method?: string;
}

export const KeyboardLayout: React.FC<KeyboardLayoutProps> = ({ selectedKeyboard }) => {
  const layout = selectedKeyboard?.layout;
  const actualStructure = selectedKeyboard?.actual_structure;
  const allButtons = actualStructure?.detected_buttons || [];
  const [showUnplacedKnown, setShowUnplacedKnown] = useState<boolean>(true); // legacy toggle (kept)
  const [dockSort, setDockSort] = useState<'name' | 'hex' | 'presses'>('name');
  const [dockFilter, setDockFilter] = useState<'all' | 'unknown' | 'known'>('all');

  // Derive extra unknown items from layout_detection.evidence
  const evidence = selectedKeyboard?.layout_detection?.evidence;
  const evidenceUsage = (evidence || [])
    .map((line) => {
      const m = line.match(/Usage\s+Found:\s+Page=0x([0-9A-Fa-f]+),\s+ID=0x([0-9A-Fa-f]+)/);
      if (!m) return null;
      const page = parseInt(m[1], 16);
      const id = parseInt(m[2], 16);
      return { page, id } as { page: number; id: number };
    })
    .filter(Boolean) as { page: number; id: number }[];

  // Any other evidence lines (as pseudo-unknown items) for visibility
  const evidenceOther = (evidence || [])
    .filter((line) => !!line && !/Usage\s+Found:/i.test(line))
    .map((line, idx) => ({
      usage_id: -1,
      name: line,
      is_present: true,
      last_seen: undefined,
      press_count: 0,
      is_known: false,
      hex_id: `E:${idx}`,
    }));

  // Minimal mapping for Keyboard/Keypad Page (0x07) usage to readable names
  const usage07ToName = (u: number): string => {
    if (u >= 0x04 && u <= 0x1D) {
      return String.fromCharCode('A'.charCodeAt(0) + (u - 0x04));
    }
    if (u >= 0x1E && u <= 0x26) {
      return String((u - 0x1E) + 1); // 1..9
    }
    if (u === 0x27) return '0';
    const table: Record<number, string> = {
      0x28: 'Enter', 0x29: 'Esc', 0x2A: 'Backspace', 0x2B: 'Tab', 0x2C: 'Space',
      0x2D: '-', 0x2E: '=', 0x2F: '[', 0x30: ']', 0x31: '\\', 0x33: ';', 0x34: "'", 0x35: '`', 0x36: ',', 0x37: '.', 0x38: '/',
      0x39: 'Caps Lock',
    };
    if (u in table) return table[u];
    if (u >= 0x3A && u <= 0x45) return `F${u - 0x39}`; // F1..F12
    if (u >= 0x68 && u <= 0x73) return `F${u - 0x39}`; // F13..F24
    return `Usage 0x${u.toString(16).toUpperCase().padStart(2, '0')}`;
  };

  // Map a layout key's label to its likely 0x07 usage id (best-effort)
  const labelToUsage07 = (label?: string): number | null => {
    if (!label) return null;
    const tokens = labelCandidates(label);
    const joined = tokens.join(' ').toLowerCase();
    // Alpha
    if (tokens.length === 1 && /^[A-Z]$/.test(tokens[0])) {
      return 0x04 + (tokens[0].charCodeAt(0) - 'A'.charCodeAt(0));
    }
    // Number row
    const numMap: Record<string, number> = {
      '1': 0x1E, '2': 0x1F, '3': 0x20, '4': 0x21, '5': 0x22,
      '6': 0x23, '7': 0x24, '8': 0x25, '9': 0x26, '0': 0x27,
    };
    for (const t of tokens) if (t in numMap) return numMap[t];
    // Common named keys
    const nameMap: Record<string, number> = {
      'esc': 0x29, 'escape': 0x29,
      'tab': 0x2B,
      'caps lock': 0x39, 'caps': 0x39,
      'enter': 0x28, 'return': 0x28,
      'space': 0x2C, 'spacebar': 0x2C,
      'backspace': 0x2A,
      'shift': 0xE1, // generic; ignore side
      'ctrl': 0xE0,
      'alt': 0xE2,
      'win': 0xE3, 'gui': 0xE3, 'meta': 0xE3,
      'menu': 0x65, 'application': 0x65,
    };
    if (joined in nameMap) return nameMap[joined];
    // Punctuation
    const punctMap: Record<string, number> = {
      '`': 0x35, '~': 0x35,
      '-': 0x2D, '_': 0x2D,
      '=': 0x2E, '+': 0x2E,
      '[': 0x2F, '{': 0x2F,
      ']': 0x30, '}': 0x30,
      '\\': 0x31, '|': 0x31,
      ';': 0x33, ':': 0x33,
      "'": 0x34, '"': 0x34,
      ',': 0x36, '<': 0x36,
      '.': 0x37, '>': 0x37,
      '/': 0x38, '?': 0x38,
    };
    for (const t of tokens) if (t in punctMap) return punctMap[t];
    // F-keys
    const fmatch = joined.match(/^f(\d{1,2})$/);
    if (fmatch) {
      const n = parseInt(fmatch[1], 10);
      if (n >= 1 && n <= 12) return 0x39 + n; // 0x3A..0x45
      if (n >= 13 && n <= 24) return 0x39 + n; // 0x68..0x73
    }
    return null;
  };

  // Generate human-readable names for different usage pages
  const getUsageName = (page: number, id: number): string => {
    if (page === 0x07) {
      return usage07ToName(id);
    } else if (page === 0x0C) {
      // Consumer page - media controls
      const consumerNames: Record<number, string> = {
        0xE2: 'Mute',
        0xE9: 'Volume Up', 
        0xEA: 'Volume Down',
        0xB5: 'Next Track',
        0xB6: 'Previous Track', 
        0xB7: 'Stop',
        0xCD: 'Play/Pause',
      };
      return consumerNames[id] || `Consumer 0x${id.toString(16).toUpperCase().padStart(2, '0')}`;
    } else if (page === 0x01) {
      // System Control page - power controls
      const systemNames: Record<number, string> = {
        0x81: 'Power',
        0x82: 'Sleep', 
        0x83: 'Wake',
      };
      return systemNames[id] || `System 0x${id.toString(16).toUpperCase().padStart(2, '0')}`;
    }
    return `0x${page.toString(16).toUpperCase()}:0x${id.toString(16).toUpperCase().padStart(2, '0')}`;
  };

  // Map evidence usages into button-like items
  const evidenceButtons = evidenceUsage.map((u) => {
    const idHex2 = `0x${u.id.toString(16).toUpperCase().padStart(2, '0')}`;
    const idHex4 = `0x${u.id.toString(16).toUpperCase().padStart(4, '0')}`;
    const pageHex = `0x${u.page.toString(16).toUpperCase()}`;
    const isKb = u.page === 0x07;
    const isMedia = u.page === 0x0C;
    const isSystem = u.page === 0x01;
    
    return {
      usage_id: u.id,
      usage_page: u.page,
      name: getUsageName(u.page, u.id),
      is_present: true,
      last_seen: undefined,
      press_count: 0,
      is_known: isKb,
      is_media: isMedia,
      is_system: isSystem,
      hex_id: isKb ? idHex4 : `${pageHex}:${idHex2}`,
      __page: u.page,
    } as any;
  });

  // Combine actual detected buttons with evidence-derived unknowns (dedupe by hex_id)
  const combinedByHex = new Map<string, any>();
  for (const b of allButtons) combinedByHex.set(b.hex_id, b);
  for (const eb of evidenceButtons) if (!combinedByHex.has(eb.hex_id)) combinedByHex.set(eb.hex_id, eb);
  // include other evidence entries too (ensures we show everything from evidence)
  for (const ob of evidenceOther) if (!combinedByHex.has(ob.hex_id)) combinedByHex.set(ob.hex_id, ob);
  const combinedButtons = Array.from(combinedByHex.values());


  // Extract candidate textual tokens from a key label
  const labelCandidates = (label: string | undefined): string[] => {
    if (!label) return [];
    const tokens = label
      .split(/\s|\n|\\n/g)
      .map((t) => t.trim())
      .filter(Boolean);
    // For combined labels like "_\n-" or "{\n[" we keep both pieces
    return tokens;
  };


  // Determine if a specific known key name matches a layout key label
  const doesKnownMatchLabel = (knownName: string, label?: string): boolean => {
    if (!label) return false;
    const name = (knownName || '').toLowerCase();
    if (!name) return false;

    const cands = labelCandidates(label).map((t) => t.toLowerCase());
    // direct token match
    for (const c of cands) if (c && (c === name)) return true;

    // modifier mapping
    const groups: Array<[string, string[]]> = [
      ['ctrl', ['left ctrl', 'right ctrl', 'ctrl']],
      ['shift', ['left shift', 'right shift', 'shift']],
      ['alt', ['left alt', 'right alt', 'alt']],
      ['win', ['left gui', 'right gui', 'gui', 'win', 'meta']],
      ['menu', ['menu', 'application']],
      ['caps', ['caps lock']],
      ['tab', ['tab']],
      ['esc', ['esc', 'escape']],
      ['enter', ['enter', 'return']],
      ['space', ['space']],
      ['backspace', ['backspace']],
    ];
    const joined = cands.join(' ');
    for (const [labelKey, variants] of groups) {
      if (joined.includes(labelKey)) {
        for (const v of variants) {
          if (name.includes(v)) return true;
        }
      }
    }

    // single characters and simple punctuation
    for (const c of cands) {
      if (c.length === 1 && name === c) return true;
      if (c === '"' && name === "'") return true;
      if (c === '|' && (name === '\\' || name.includes('backslash'))) return true;
    }

    return false;
  };

  // Usage-to-coordinate mapping tables for different physical layouts
  const createUsageToCoordinateMap = (layoutKind: string) => {
    const baseMap = new Map<number, { x: number, y: number, w?: number, h?: number }>();
    
    // Common keys for all layouts (ANSI base)
    // Top row (Function keys)
    baseMap.set(0x29, { x: 0, y: 0 }); // Esc
    baseMap.set(0x3A, { x: 2, y: 0 }); // F1
    baseMap.set(0x3B, { x: 3, y: 0 }); // F2
    baseMap.set(0x3C, { x: 4, y: 0 }); // F3
    baseMap.set(0x3D, { x: 5, y: 0 }); // F4
    baseMap.set(0x3E, { x: 6.5, y: 0 }); // F5
    baseMap.set(0x3F, { x: 7.5, y: 0 }); // F6
    baseMap.set(0x40, { x: 8.5, y: 0 }); // F7
    baseMap.set(0x41, { x: 9.5, y: 0 }); // F8
    baseMap.set(0x42, { x: 11, y: 0 }); // F9
    baseMap.set(0x43, { x: 12, y: 0 }); // F10
    baseMap.set(0x44, { x: 13, y: 0 }); // F11
    baseMap.set(0x45, { x: 14, y: 0 }); // F12
    
    // Number row
    baseMap.set(0x35, { x: 0, y: 1.5 }); // `
    baseMap.set(0x1E, { x: 1, y: 1.5 }); // 1
    baseMap.set(0x1F, { x: 2, y: 1.5 }); // 2
    baseMap.set(0x20, { x: 3, y: 1.5 }); // 3
    baseMap.set(0x21, { x: 4, y: 1.5 }); // 4
    baseMap.set(0x22, { x: 5, y: 1.5 }); // 5
    baseMap.set(0x23, { x: 6, y: 1.5 }); // 6
    baseMap.set(0x24, { x: 7, y: 1.5 }); // 7
    baseMap.set(0x25, { x: 8, y: 1.5 }); // 8
    baseMap.set(0x26, { x: 9, y: 1.5 }); // 9
    baseMap.set(0x27, { x: 10, y: 1.5 }); // 0
    baseMap.set(0x2D, { x: 11, y: 1.5 }); // -
    baseMap.set(0x2E, { x: 12, y: 1.5 }); // =
    baseMap.set(0x2A, { x: 13, y: 1.5, w: 2 }); // Backspace
    
    // QWERTY row
    baseMap.set(0x2B, { x: 0, y: 2.5, w: 1.5 }); // Tab
    baseMap.set(0x14, { x: 1.5, y: 2.5 }); // Q
    baseMap.set(0x1A, { x: 2.5, y: 2.5 }); // W
    baseMap.set(0x08, { x: 3.5, y: 2.5 }); // E
    baseMap.set(0x15, { x: 4.5, y: 2.5 }); // R
    baseMap.set(0x17, { x: 5.5, y: 2.5 }); // T
    baseMap.set(0x1C, { x: 6.5, y: 2.5 }); // Y
    baseMap.set(0x18, { x: 7.5, y: 2.5 }); // U
    baseMap.set(0x0C, { x: 8.5, y: 2.5 }); // I
    baseMap.set(0x12, { x: 9.5, y: 2.5 }); // O
    baseMap.set(0x13, { x: 10.5, y: 2.5 }); // P
    baseMap.set(0x2F, { x: 11.5, y: 2.5 }); // [
    baseMap.set(0x30, { x: 12.5, y: 2.5 }); // ]
    
    // ASDF row
    baseMap.set(0x39, { x: 0, y: 3.5, w: 1.75 }); // Caps Lock
    baseMap.set(0x04, { x: 1.75, y: 3.5 }); // A
    baseMap.set(0x16, { x: 2.75, y: 3.5 }); // S
    baseMap.set(0x07, { x: 3.75, y: 3.5 }); // D
    baseMap.set(0x09, { x: 4.75, y: 3.5 }); // F
    baseMap.set(0x0A, { x: 5.75, y: 3.5 }); // G
    baseMap.set(0x0B, { x: 6.75, y: 3.5 }); // H
    baseMap.set(0x0D, { x: 7.75, y: 3.5 }); // J
    baseMap.set(0x0E, { x: 8.75, y: 3.5 }); // K
    baseMap.set(0x0F, { x: 9.75, y: 3.5 }); // L
    baseMap.set(0x33, { x: 10.75, y: 3.5 }); // ;
    baseMap.set(0x34, { x: 11.75, y: 3.5 }); // '
    
    // ZXCV row
    baseMap.set(0xE1, { x: 0, y: 4.5, w: 2.25 }); // Left Shift
    baseMap.set(0x1D, { x: 2.25, y: 4.5 }); // Z
    baseMap.set(0x1B, { x: 3.25, y: 4.5 }); // X
    baseMap.set(0x06, { x: 4.25, y: 4.5 }); // C
    baseMap.set(0x19, { x: 5.25, y: 4.5 }); // V
    baseMap.set(0x05, { x: 6.25, y: 4.5 }); // B
    baseMap.set(0x11, { x: 7.25, y: 4.5 }); // N
    baseMap.set(0x10, { x: 8.25, y: 4.5 }); // M
    baseMap.set(0x36, { x: 9.25, y: 4.5 }); // ,
    baseMap.set(0x37, { x: 10.25, y: 4.5 }); // .
    baseMap.set(0x38, { x: 11.25, y: 4.5 }); // /
    
    // Bottom row
    baseMap.set(0xE0, { x: 0, y: 5.5, w: 1.25 }); // Left Ctrl
    baseMap.set(0xE3, { x: 1.25, y: 5.5, w: 1.25 }); // Left GUI/Win
    baseMap.set(0xE2, { x: 2.5, y: 5.5, w: 1.25 }); // Left Alt
    baseMap.set(0x2C, { x: 3.75, y: 5.5, w: 6.25 }); // Space
    baseMap.set(0xE6, { x: 10, y: 5.5, w: 1.25 }); // Right Alt
    baseMap.set(0xE7, { x: 11.25, y: 5.5, w: 1.25 }); // Right GUI/Win
    baseMap.set(0x65, { x: 12.5, y: 5.5, w: 1.25 }); // Menu
    baseMap.set(0xE4, { x: 13.75, y: 5.5, w: 1.25 }); // Right Ctrl
    
    // Layout-specific adjustments
    if (layoutKind?.toLowerCase().includes('iso')) {
      // ISO layout adjustments
      baseMap.set(0x31, { x: 13.5, y: 2.5, w: 1.5 }); // \ (Non-US #)
      baseMap.set(0x28, { x: 13, y: 3.5, w: 2.25 }); // Enter (ISO enter)
      baseMap.set(0x64, { x: 1.25, y: 4.5 }); // Non-US \ (102nd key)
      baseMap.set(0xE5, { x: 12.25, y: 4.5, w: 2.75 }); // Right Shift (ISO)
    } else if (layoutKind?.toLowerCase().includes('jis')) {
      // JIS layout adjustments
      baseMap.set(0x87, { x: 13, y: 3.5 }); // International1 (\|)
      baseMap.set(0x88, { x: 2.5, y: 5.5 }); // International2 (無変換)
      baseMap.set(0x8A, { x: 8, y: 5.5 }); // International4 (変換)
      baseMap.set(0x8B, { x: 9.25, y: 5.5 }); // International5 (カタカナ/ひらがな)
      baseMap.set(0x90, { x: 10.5, y: 5.5 }); // LANG1 (かな)
      baseMap.set(0x91, { x: 11.75, y: 5.5 }); // LANG2 (英数)
      baseMap.set(0x28, { x: 14, y: 3.5 }); // Enter
      baseMap.set(0xE5, { x: 12.25, y: 4.5, w: 1.75 }); // Right Shift (JIS)
    } else {
      // ANSI layout
      baseMap.set(0x31, { x: 13.5, y: 2.5, w: 1.5 }); // \ 
      baseMap.set(0x28, { x: 13, y: 3.5, w: 2.25 }); // Enter
      baseMap.set(0xE5, { x: 12.25, y: 4.5, w: 2.75 }); // Right Shift
    }
    
    return baseMap;
  };

  // Build matched pairs using Usage-ID direct matching first
  const matchedKnownHex = new Set<string>();
  const matchedPairs: Array<{ button: any; key: KeyInfo; keyIndex: number }> = [];
  
  if (layout && layout.keys && layout.keys.length > 0) {
    // Create usage-to-coordinate mapping based on detected layout kind
    const layoutKind = selectedKeyboard?.layout_detection?.kind || 'Ansi';
    const usageToCoords = createUsageToCoordinateMap(layoutKind);
    
    // Build usage->key indices map from layout labels (fallback method)
    const usageToKeyIdx = new Map<number, number[]>();
    layout.keys.forEach((k, i) => {
      const u = labelToUsage07(k.label);
      if (u != null) {
        const arr = usageToKeyIdx.get(u) || [];
        arr.push(i);
        usageToKeyIdx.set(u, arr);
      }
    });
    
    // Track which layout keys have been used
    const used = new Set<number>();
    const kbCandidates = evidenceButtons.filter((b) => b.__page === 0x07);
    
    // First pass: Try direct usage-to-coordinate mapping
    for (const b of kbCandidates) {
      const u = b.usage_id;
      const coords = usageToCoords.get(u);
      
      if (coords) {
        // Find layout key at these approximate coordinates
        const tolerance = 0.5; // Allow some tolerance for coordinate matching
        const matchingKeyIdx = layout.keys.findIndex((k, i) => 
          !used.has(i) && 
          Math.abs(k.physical_x - coords.x) < tolerance && 
          Math.abs(k.physical_y - coords.y) < tolerance
        );
        
        if (matchingKeyIdx >= 0) {
          used.add(matchingKeyIdx);
          matchedKnownHex.add(b.hex_id.toString().toUpperCase());
          matchedPairs.push({ button: b, key: layout.keys[matchingKeyIdx], keyIndex: matchingKeyIdx });
          continue;
        }
      }
      
      // Second pass: Try usage-based matching from layout labels
      const options = (usageToKeyIdx.get(u) || []).filter((i) => !used.has(i));
      const idx = options.length > 0 ? options[0] : -1;
      if (idx >= 0) {
        used.add(idx);
        matchedKnownHex.add(b.hex_id.toString().toUpperCase());
        matchedPairs.push({ button: b, key: layout.keys[idx], keyIndex: idx });
      }
    }
    
    // Third pass: Fallback heuristic label matching
    for (const b of kbCandidates) {
      if (matchedKnownHex.has(b.hex_id)) continue;
      const idx = layout.keys.findIndex((k, i) => !used.has(i) && doesKnownMatchLabel(b.name, k.label));
      if (idx >= 0) {
        used.add(idx);
        matchedKnownHex.add(b.hex_id.toString().toUpperCase());
        matchedPairs.push({ button: b, key: layout.keys[idx], keyIndex: idx });
      }
    }
  }

  // Separate buttons by type
  const unplacedAll = combinedButtons.filter((b) => {
    const hex = (b.hex_id || '').toString().toUpperCase();
    if (matchedKnownHex.has(hex)) return false;
    return true;
  });

  // Group unplaced buttons by type
  const keyboardUnplaced = unplacedAll.filter((b) => b.__page === 0x07 || (!b.is_media && !b.is_system && !b.__page));
  const mediaButtons = unplacedAll.filter((b) => b.is_media || b.__page === 0x0C);
  const systemButtons = unplacedAll.filter((b) => b.is_system || b.__page === 0x01);
  const otherPageButtons = unplacedAll.filter((b) => 
    b.__page && b.__page !== 0x07 && b.__page !== 0x0C && b.__page !== 0x01 && !b.is_media && !b.is_system
  );

  // Filter and sort for main dock (keyboard keys)
  const filteredUnplaced = keyboardUnplaced.filter((b) =>
    dockFilter === 'all' ? true : dockFilter === 'unknown' ? !b.is_known : b.is_known
  );
  const sortedUnplaced = [...filteredUnplaced].sort((a, b) => {
    switch (dockSort) {
      case 'hex':
        return a.hex_id.localeCompare(b.hex_id);
      case 'presses':
        return (b.press_count || 0) - (a.press_count || 0);
      default:
        return (a.name || '').localeCompare(b.name || '');
    }
  });

  // Selected detail panel state
  type DetailItem = {
    source: 'grid' | 'layout';
    button?: any; // evidence or detected button-like
    keyInfo?: KeyInfo;
  };
  const [selectedDetail, setSelectedDetail] = useState<DetailItem | null>(null);

  // Key monitor window functions
  const openKeyMonitorWindow = async (deviceId: string) => {
    try {
      console.log('Opening key monitor window for device:', deviceId);
      console.log('Starting key monitoring sequence...');
      
      // 監視ウィンドウを開く
      const windowResult = await invoke('open_key_monitor_window', { deviceId });
      console.log('Key monitor window opened successfully:', windowResult);
      
      // キー監視を開始
      const monitoringResult = await invoke('start_key_monitoring', { deviceId });
      console.log('Key monitoring started successfully:', monitoringResult);
      
    } catch (error) {
      console.error('Failed to open key monitor window:', error);
      console.error('Error details:', JSON.stringify(error, null, 2));
    }
  };

  // Detected keys list window function
  const openDetectedKeysWindow = async (keyboard: any) => {
    try {
      const evidence = keyboard.layout_detection?.evidence || [];
      const title = `検出されたキー - ${keyboard.name}`;
      
      // 既存のkeys.htmlを使用してクエリパラメータで情報を渡す
      const evidenceParam = encodeURIComponent(JSON.stringify(evidence));
      const url = `keys.html?title=${encodeURIComponent(title)}&evidence=${evidenceParam}`;
      
      await invoke('open_detected_keys_window', { 
        deviceId: keyboard.id,
        title,
        url 
      });
    } catch (error) {
      console.error('Failed to open detected keys window:', error);
    }
  };

  const baseWidthPx = (layout?.total_width || 0) * 40;
  const baseHeightPx = (layout?.total_height || 0) * 40;

  // Unplaced grid layout (square-ish)
  const unplacedCount = sortedUnplaced.length;
  const gridCols = unplacedCount > 0 ? Math.ceil(Math.sqrt(unplacedCount)) : 0;
  const gridRows = unplacedCount > 0 ? Math.ceil(unplacedCount / gridCols) : 0;
  const cellSize = 40; // 1u
  const gridGap = 40;  // gap between layout and grid
  const gridWidthPx = gridCols * cellSize;
  const gridOffsetX = 0; // place grid on the far left
  const layoutOffsetX = unplacedCount > 0 ? (gridWidthPx + gridGap) : 0; // shift the layout to the right of the grid

  const widthPx = Math.max(620, layoutOffsetX + baseWidthPx);
  const heightPx = Math.max(280, Math.max(baseHeightPx, gridRows > 0 ? gridRows * cellSize : 0));
  console.log(matchedPairs);

  return (
    <div className="keyboard-layout">
      <div className="keyboard-header">
        <h2>キーボード設定</h2>
        <div className="selected-keyboard">
          {selectedKeyboard ? (
            <div>
              <p>選択中: {selectedKeyboard.name}</p>
              {layout && (
                <p className="keyboard-type">レイアウト: {layout.keyboard_type}</p>
              )}
              {actualStructure && (
                <p className="detection-info">
                  検出: {actualStructure.total_buttons}個のボタン ({actualStructure.discovery_method})
                </p>
              )}
              <label className="toggle-unplaced">
                <input
                  type="checkbox"
                  checked={showUnplacedKnown}
                  onChange={(e) => setShowUnplacedKnown(e.target.checked)}
                />
                未配置（Known）を表示
              </label>
            </div>
          ) : (
            <p>キーボードを選択してください</p>
          )}
        </div>
      </div>

      <div className="keyboard-content">
        <div className="keyboard-container">
          <div
            className="keyboard"
            style={{ width: `${widthPx}px`, height: `${heightPx}px` }}
          >
            {/* Render matched physical buttons at their layout positions */}
            {matchedPairs.map(({ button, key }, index) => (
              <div
                key={`${button.hex_id}-matched-${index}`}
                className={`key detected-key`}
                style={{
                  left: `${layoutOffsetX + key.physical_x * 40}px`,
                  top: `${key.physical_y * 40}px`,
                  width: `${key.width * 40 - 2}px`,
                  height: `${key.height * 40 - 2}px`
                }}
                title={`${button.name} • ${button.hex_id}`}
                onClick={() => setSelectedDetail({ source: 'layout', button, keyInfo: key })}
              >
                <div className="key-label">{key.label || button.name}</div>
                <div className="key-mapping">{button.hex_id}</div>
                <div className="detected-badge" title="検出済み">●</div>
              </div>
            ))}

            {keyboardUnplaced.length > 0 && (
              <>
                <div className="unplaced-grid-title" style={{ left: `${gridOffsetX}px`, top: `0px` }}>
                  未配置キー ({sortedUnplaced.length}/{keyboardUnplaced.length})
                  <span className="grid-controls">
                    <label>
                      表示
                      <select value={dockFilter} onChange={(e) => setDockFilter(e.target.value as any)}>
                        <option value="all">すべて</option>
                        <option value="unknown">不明のみ</option>
                        <option value="known">未配置のみ</option>
                      </select>
                    </label>
                    <label>
                      並び
                      <select value={dockSort} onChange={(e) => setDockSort(e.target.value as any)}>
                        <option value="name">名前</option>
                        <option value="hex">HEX</option>
                        <option value="presses">押下回数</option>
                      </select>
                    </label>
                  </span>
                </div>
                {sortedUnplaced.map((btn, idx) => {
                  const col = idx % gridCols;
                  const row = Math.floor(idx / gridCols);
                  return (
                    <div
                      key={`${btn.hex_id}-${idx}`}
                      className={`unplaced-square ${btn.is_known ? 'known' : 'unknown'}`}
                      style={{
                        left: `${gridOffsetX + col * cellSize}px`,
                        top: `${row * cellSize}px`,
                        width: `${cellSize - 2}px`,
                        height: `${cellSize - 2}px`,
                      }}
                      title={`${btn.name} • ${btn.hex_id}${btn.is_known ? '（未配置）' : '（不明）'}`}
                      onClick={() => setSelectedDetail({ source: 'grid', button: btn })}
                    >
                      <div className="sq-name">{btn.name}</div>
                      <div className="sq-hex">{btn.hex_id}</div>
                    </div>
                  );
                })}
              </>
            )}

            {/* Media/System/Other Controls Dock */}
            {(mediaButtons.length > 0 || systemButtons.length > 0 || otherPageButtons.length > 0) && (
              <div className="media-system-dock" style={{ 
                left: `${layoutOffsetX + baseWidthPx + 20}px`, 
                top: `${Math.max(baseHeightPx - 200, 20)}px`,
                width: '180px'
              }}>
                {mediaButtons.length > 0 && (
                  <div className="media-controls-section">
                    <div className="dock-section-title">メディア ({mediaButtons.length})</div>
                    <div className="dock-buttons">
                      {mediaButtons.map((btn, idx) => (
                        <div
                          key={`media-${btn.hex_id}-${idx}`}
                          className="dock-button media-button"
                          title={`${btn.name} • ${btn.hex_id}`}
                          onClick={() => setSelectedDetail({ source: 'grid', button: btn })}
                        >
                          <div className="dock-btn-name">{btn.name}</div>
                          <div className="dock-btn-hex">{btn.hex_id}</div>
                        </div>
                      ))}
                    </div>
                  </div>
                )}
                
                {systemButtons.length > 0 && (
                  <div className="system-controls-section">
                    <div className="dock-section-title">システム ({systemButtons.length})</div>
                    <div className="dock-buttons">
                      {systemButtons.map((btn, idx) => (
                        <div
                          key={`system-${btn.hex_id}-${idx}`}
                          className="dock-button system-button"
                          title={`${btn.name} • ${btn.hex_id}`}
                          onClick={() => setSelectedDetail({ source: 'grid', button: btn })}
                        >
                          <div className="dock-btn-name">{btn.name}</div>
                          <div className="dock-btn-hex">{btn.hex_id}</div>
                        </div>
                      ))}
                    </div>
                  </div>
                )}

                {otherPageButtons.length > 0 && (
                  <div className="other-controls-section">
                    <div className="dock-section-title">その他 ({otherPageButtons.length})</div>
                    <div className="dock-buttons">
                      {otherPageButtons.map((btn, idx) => (
                        <div
                          key={`other-${btn.hex_id}-${idx}`}
                          className="dock-button other-button"
                          title={`${btn.name} • ${btn.hex_id} • Page 0x${btn.__page?.toString(16).toUpperCase().padStart(2, '0')}`}
                          onClick={() => setSelectedDetail({ source: 'grid', button: btn })}
                        >
                          <div className="dock-btn-name">{btn.name}</div>
                          <div className="dock-btn-hex">{btn.hex_id}</div>
                        </div>
                      ))}
                    </div>
                  </div>
                )}
              </div>
            )}
          </div>
        </div>

        {/* 既存の検出一覧は維持 */}
        {selectedKeyboard && (
          <div className="detected-buttons-section">
            <div className="detected-buttons-header">
              <h3>検出されたボタン</h3>
              <div className="buttons-group">
                <button 
                  className="key-list-btn"
                  onClick={() => openDetectedKeysWindow(selectedKeyboard)}
                  title="検出されたキー一覧を別ウィンドウで表示"
                >
                  📋 キー一覧
                </button>
                <button 
                  className="key-monitor-btn"
                  onClick={() => openKeyMonitorWindow(selectedKeyboard.id)}
                  title="リアルタイムキー監視ウィンドウを開く"
                >
                  📊 キー監視
                </button>
              </div>
            </div>
            {actualStructure && (
              <div className="detected-buttons-grid">
                {actualStructure.detected_buttons.map((button, index) => (
                <div
                  key={index}
                  className={`detected-button ${button.is_known ? 'known-button' : 'unknown-button'}`}
                  title={`Usage ID: ${button.hex_id}, 押下回数: ${button.press_count}`}
                  onClick={() => setSelectedDetail({ source: 'grid', button })}
                >
                  <div className="button-name">
                    {button.name}
                  </div>
                  <div className="button-details">
                    <span className="hex-id">{button.hex_id}</span>
                    {!button.is_known && (
                      <span className="unknown-indicator">不明</span>
                    )}
                  </div>
                  {button.press_count > 0 && (
                    <div className="press-count">
                      {button.press_count}回押下
                    </div>
                  )}
                </div>
                ))}
              </div>
            )}
          </div>
        )}

        {/* Key Detail Panel */}
        {selectedDetail && (
          <div className="key-detail-panel" onClick={() => setSelectedDetail(null)}>
            <div className="key-detail-card" onClick={(e) => e.stopPropagation()}>
              <div className="kd-header">
                <strong>{selectedDetail.button?.name || selectedDetail.keyInfo?.label || 'Key'}</strong>
                <button className="kd-close" onClick={() => setSelectedDetail(null)}>×</button>
              </div>
              <div className="kd-section">
                <div className="kd-row"><span>HEX</span><code>{selectedDetail.button?.hex_id || '-'}</code></div>
                <div className="kd-row"><span>Usage ID</span><code>{typeof selectedDetail.button?.usage_id === 'number' ? `0x${selectedDetail.button.usage_id.toString(16).toUpperCase().padStart(2,'0')} (${selectedDetail.button.usage_id})` : '-'}</code></div>
                <div className="kd-row"><span>Usage Page</span><code>{selectedDetail.button?.__page != null ? `0x${selectedDetail.button.__page.toString(16).toUpperCase()}` : 'N/A'}</code></div>
                <div className="kd-row"><span>Known?</span><code>{selectedDetail.button?.is_known ? 'Yes' : 'No'}</code></div>
                <div className="kd-row"><span>Presses</span><code>{selectedDetail.button?.press_count ?? '-'}</code></div>
                <div className="kd-row"><span>Last Seen</span><code>{selectedDetail.button?.last_seen ? new Date(selectedDetail.button.last_seen).toLocaleString() : '-'}</code></div>
              </div>
              {selectedDetail.keyInfo && (
                <div className="kd-section">
                  <div className="kd-row"><span>Label</span><code>{selectedDetail.keyInfo.label}</code></div>
                  <div className="kd-row"><span>Scan Code</span><code>{`0x${selectedDetail.keyInfo.scan_code.toString(16).toUpperCase()} (${selectedDetail.keyInfo.scan_code})`}</code></div>
                  <div className="kd-row"><span>Key Code</span><code>{`0x${selectedDetail.keyInfo.key_code.toString(16).toUpperCase()} (${selectedDetail.keyInfo.key_code})`}</code></div>
                  <div className="kd-row"><span>Grid Pos (u)</span><code>{`x=${selectedDetail.keyInfo.physical_x}, y=${selectedDetail.keyInfo.physical_y}, w=${selectedDetail.keyInfo.width}, h=${selectedDetail.keyInfo.height}`}</code></div>
                  <div className="kd-row"><span>Grid Pos (px)</span><code>{`x=${Math.round(selectedDetail.keyInfo.physical_x*40)}, y=${Math.round(selectedDetail.keyInfo.physical_y*40)}, w=${Math.round(selectedDetail.keyInfo.width*40)}, h=${Math.round(selectedDetail.keyInfo.height*40)}`}</code></div>
                </div>
              )}
              {selectedKeyboard && (
                <div className="kd-section">
                  <div className="kd-row"><span>Keyboard</span><code>{selectedKeyboard.name}</code></div>
                  {selectedKeyboard.layout_detection && (
                    <div className="kd-row"><span>Detection</span><code>{`${selectedKeyboard.layout_detection.method || ''} (${Math.round((selectedKeyboard.layout_detection.confidence || 0)*100)}%)`}</code></div>
                  )}
                </div>
              )}
            </div>
          </div>
        )}
      </div>
    </div>
  );
};
