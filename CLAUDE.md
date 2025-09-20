# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

This is a Tauri application for keyboard remapping built with React, TypeScript, and Rust. The application features sophisticated physical keyboard layout detection using Windows HID APIs, displaying a virtual keyboard representation with real-time key mapping visualization.

## Architecture

- **Frontend**: React 19 with TypeScript, built using Vite
- **Backend**: Rust using Tauri framework for desktop app functionality
- **Build System**: Tauri handles the build process, coordinating between frontend and backend
- **Package Manager**: Bun (not npm/yarn)
- **UI Layout**: 70%-30% split with keyboard visualization on left, connected keyboards list on right

### Tauri Version Configuration
**Frontend Dependencies (package.json)**:
- `@tauri-apps/api`: 2.8.0
- `@tauri-apps/plugin-opener`: 2.5.0
- `@tauri-apps/cli`: 2.8.0 (devDependency)

**Backend Dependencies (Cargo.toml)**:
- `tauri`: 2.8.4 (exact version pinned)
- `tauri-plugin-opener`: 2.5.0
- `tauri-build`: 2 (latest in v2 range)

**Important**: All Tauri components are aligned to v2.8.x for compatibility. The Rust side uses exact version pinning (`=2.8.4`) while frontend uses caret range (`2.8.0`) for patch updates.

### Key Components

- `src/`: React frontend code
  - `src/App.tsx`: Main application component with keyboard list and selection logic
  - `src/KeyboardLayout.tsx`: Virtual keyboard visualization component
  - `src/key-monitor.tsx`: Real-time key monitoring React component
  - `src/main.tsx`: Main app entry point
- `src-tauri/`: Rust backend code with Tauri commands
  - `src-tauri/src/lib.rs`: Tauri frontend communication layer with commands
  - `src-tauri/src/types.rs`: Data structures and type definitions
  - `src-tauri/src/keyboard_layouts.rs`: Keyboard layout definitions and detection logic
  - `src-tauri/src/key_listener.rs`: Raw Input-based keyboard monitoring
  - `src-tauri/src/keyboard_detector.rs`: Advanced physical layout detection system
  - `src-tauri/src/modules/`: Modular components (HID, Raw Input)
- `public/`: Static assets and HTML entry points
  - `keys.html`: Static HTML page for detected keys display

## Physical Keyboard Layout Detection System

### 4-Level Detection Hierarchy
The system implements a sophisticated fallback detection mechanism:

1. **Level 4 - Vendor Raw HID** (Future extension): VIA/Vial/QMK integration hooks
2. **Level 3 - HID Usage Analysis** (Primary method): Windows HID descriptor enumeration
3. **Level 1 - RawInput Analysis** (Auxiliary): Windows RawInput device properties
4. **Level 0 - OS Layout Detection** (Last resort): System keyboard layout analysis

### Supported Physical Layouts
- **ANSI**: Standard US 104-key layout
- **ISO**: European layout with additional key (105-key)
- **JIS**: Japanese layout with conversion keys (109-key)

### Detection Features
- Confidence scoring (0.0-1.0)
- Evidence collection for debugging
- Cross-platform compatibility (Windows primary, Unix fallback)
- Vendor ID/Product ID heuristics
- Product name analysis

## Frontend Features

### Keyboard Visualization
- Accurate physical key positioning using CSS transforms
- Real-time key mapping display
- Hex scan code display for unmapped keys (format: `0xXX`)
- Visual distinction between mapped and unmapped keys
- Responsive design with proper scaling

### Evidence-Driven Rendering
- Left grid lists all "unplaced/unknown" items as square cells from actual detection + `layout_detection.evidence`
- Layout renders matched Keyboard/Keypad page (0x07) items at their positions
- Matching order: Usage-ID match (preferred) → label heuristics fallback
- Grid controls: filter (all/unknown/known), sort (name/hex/presses). Horizontal scrolling enabled
- Click any key to open a rich detail panel with HEX, usage/page, presses, last_seen info

### UI Components
- **Sidebar (30%)**: Connected keyboards list with:
  - Keyboard name and vendor/product IDs
  - Physical layout detection results
  - Confidence percentage
  - Selection interface
- **Main Area (70%)**: Virtual keyboard display with:
  - Left: square grid of unplaced/unknown items
  - Right: physical key layout with matched evidence
  - Key labels and mapping info with hover and detail on click
  - Horizontal scroll for extended layouts

### Styling Features
- Dark mode support via CSS media queries
- Gradient backgrounds for modern appearance
- Hover and active states for interactive keys
- Responsive typography scaling
- Color-coded unmapped keys (red highlighting)

## Common Development Commands

### Development
```bash
# Start development server (runs both frontend and Tauri dev)
bun run tauri dev

# Frontend-only development
bun run dev
```

### Building
```bash
# Build for production
bun run tauri build

# Frontend build only
bun run build  # Runs: tsc && vite build
```

### Testing
No test scripts are currently configured in package.json.

## Real-time Key Monitoring System

### Architecture
The application implements a sophisticated real-time key monitoring system using **Windows Raw Input API** for system-wide keyboard event capture:

- **Global KeyListener**: Single `Arc<KeyListener>` instance shared across the application using `OnceLock`
- **Raw Input Integration**: Direct Windows API calls for reliable administrator-level key monitoring
- **Event Broadcasting**: Captured key events are immediately emitted to monitoring windows via Tauri events
- **Multi-window Support**: Each keyboard device can have its own monitoring window

### Key Monitoring Windows
- **React Component**: `src/key-monitor.tsx` - Dedicated React component for real-time key event display
- **Entry Point**: Uses Vite's multi-page setup with separate entry point
- **Tauri API Integration**: Uses modern ES modules with `import { listen } from "@tauri-apps/api/event"`
- **Event Listeners**:
  - `device_info`: Receives keyboard device information
  - `key_events`: Receives real-time key press events as arrays

### Key Event Flow
```
Keyboard → Raw Input (WM_INPUT) → KeyListener → Event Handler → Tauri::emit() → Frontend Window
```

1. **Hardware**: Physical key press detected by Windows Raw Input API
2. **Processing**: `KeyListener::create_key_event()` converts Raw Input data to `KeyPressEvent`
3. **Broadcasting**: Event handler emits to specific monitoring window
4. **Display**: Frontend receives via `listen('key_events')` and updates UI

### Key Event Data Structure
```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeyPressEvent {
    pub key_name: String,       // Human-readable name (e.g., "A", "Enter")
    pub scan_code: Option<u32>, // Hardware scan code
    pub usage_id: Option<u16>,  // HID Usage ID (0x04 for 'A')
    pub hex_id: String,         // Formatted hex (e.g., "0x0004")
    pub timestamp: u64,         // Unix timestamp in milliseconds
    pub is_unknown: bool,       // Whether key is unmapped
    pub raw_code: Option<u64>,  // Raw Virtual Key code for compatibility
}
```

## Hardware Integration

The project includes extensive hardware interaction capabilities:

### Windows APIs Used
- **Raw Input API**: RegisterRawInputDevices, GetRawInputData, WM_INPUT message handling
- **HID API**: Windows HID functions (HidD_GetPreparsedData, HidP_GetCaps, HidP_GetButtonCaps)
- **File System**: CreateFileW for device handle access
- **Keyboard API**: GetKeyboardLayout for OS logical layout hints
- **Window Management**: CreateWindowExW, GetMessageW for message loop handling

### Rust Dependencies
- `hidapi`: Cross-platform HID device communication
- `windows`: Native Windows API bindings for Raw Input (version 0.58)
- `anyhow`: Error handling
- `serde`: Data serialization with `serde_json` and `serde_repr`
- `winres`: Windows resource embedding (for administrator privileges)
- `chrono`: Date/time handling
- `thiserror`: Error type derivation

### Key Features
- Physical layout analysis using HID usage inspection + heuristics
- Virtual keyboard visualization with unmapped hex display
- Real-time key monitoring with live key press detection and event broadcasting
- Basic device monitoring with manual refresh from UI
- Hot-plug detection not yet automatic (planned feature)

## Data Structures

### TypeScript Types
```typescript
type PhysicalLayoutKind = "Ansi" | "Iso" | "Jis" | "Unknown";

interface LayoutDetection {
  kind: PhysicalLayoutKind;
  confidence: number;
  evidence: string[];
  method: string;
}

interface Keyboard {
  id: string;
  name: string;
  vendor_id: number;
  product_id: number;
  layout?: KeyboardLayout;
  physical_layout?: PhysicalLayoutKind;
  layout_detection?: LayoutDetection;
  actual_structure?: ActualKeyboardStructure;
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
```

### Rust Structures
```rust
#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum PhysicalLayoutKind {
    Ansi, Iso, Jis, Unknown
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LayoutDetection {
    pub kind: PhysicalLayoutKind,
    pub confidence: f32,
    pub evidence: Vec<String>,
    pub method: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PhysicalButton {
    pub usage_id: u16,
    pub name: String,
    pub is_present: bool,
    pub last_seen: Option<u64>,
    pub press_count: u32,
    pub is_known: bool,
    pub hex_id: String,
}
```

## Tauri Configuration

- **App identifier**: `com.mizuiro-rivi.kbd-remap`
- **Dev server**: `http://localhost:1420` (Vite, fixed port)
- **Build pipeline**: Configured in `src-tauri/tauri.conf.json`
- **Build hooks**:
  - Before dev: `bun run dev`
  - Before build: `bun run build`
- **Default window**: 800×600

### Tauri v2.8.x API Usage Guidelines

**Frontend Event Handling**:
```typescript
// ✅ Correct: Use ESM imports from @tauri-apps/api
import { listen } from "@tauri-apps/api/event";
import { invoke } from "@tauri-apps/api/core";
import { WebviewWindow } from "@tauri-apps/api/webviewWindow";

// Event listeners with proper cleanup
React.useEffect(() => {
  const unsubscribes: Array<() => void> = [];

  listen("device_info", (event) => {
    console.log('Device info:', event.payload);
  }).then(unsub => unsubscribes.push(unsub));

  return () => unsubscribes.forEach(unsub => unsub());
}, []);
```

**Backend Window Creation**:
```rust
// ✅ Window creation with Tauri v2.8.4
let window = tauri::WebviewWindowBuilder::new(
    &app,
    &window_label,
    tauri::WebviewUrl::App("key-monitor.html".parse().unwrap())
)
.title("Key Monitor")
.inner_size(600.0, 400.0)
.resizable(true)
.build()?;

// Event emission to specific window
window.emit("device_info", &device_id)?;
window.emit("key_events", &vec![key_event])?;
```

### Multi-Page Window Architecture

**Vite Configuration**:
```typescript
// vite.config.ts
export default defineConfig({
  plugins: [react()],
  build: {
    rollupOptions: {
      input: {
        main: resolve(__dirname, "index.html"),
        keyMonitor: resolve(__dirname, "key-monitor.html")
      }
    }
  }
});
```

**Entry Point Setup**:
- Main app: `index.html` → `src/main.tsx` → `App.tsx`
- Key monitor: Separate React component in `src/key-monitor.tsx`
- Static keys display: `public/keys.html` (simple HTML page)

## Windows Privilege Requirements

### Administrator Privileges for Raw Input
The Raw Input-based keyboard monitoring requires administrator privileges for system-wide key capture:

- **Windows Manifest**: `app.manifest` embedded via `winres` build system
- **UAC Level**: `requireAdministrator` for unrestricted keyboard access
- **Session Isolation**: Raw Input bypasses Windows UIPI (User Interface Privilege Isolation)

### Build Configuration
```toml
# Cargo.toml - Windows-specific dependencies
[target.'cfg(windows)'.dependencies]
windows = { version = "0.58", features = [
  "Win32_Devices_HumanInterfaceDevice",
  "Win32_Devices_DeviceAndDriverInstallation",
  "Win32_Foundation",
  "Win32_Storage_FileSystem",
  "Win32_System_IO",
  "Win32_UI_Input_KeyboardAndMouse",
  "Win32_UI_Input",
  "Win32_System_Registry",
  "Win32_Security",
  "Win32_UI_WindowsAndMessaging",
  "Win32_System_LibraryLoader",
  "Win32_Graphics_Gdi",
] }

[target.'cfg(windows)'.build-dependencies]
winres = "0.1"
```

## Known Issues & Solutions

### Common Build Issues
1. **Bundle Identifier**: Must use hyphens, not underscores (`com.mizuiro-rivi.kbd-remap`)
2. **Windows API Features**: Ensure all required Windows API features are enabled in Cargo.toml
3. **Type Mismatches**: Rust enums serialize as strings in TypeScript
4. **Administrator Privileges**: App requires admin rights for Raw Input keyboard monitoring

### Debugging Tips
- Check browser console for frontend errors
- Monitor Rust stdout (`println!`) for backend traces
- Verify HID device permissions on Windows
- On non-Windows platforms, expect limited layout detection (heuristics only)
- Use `更新` (Update) button to manually reload keyboard list

### HID Usage Debugging
- **Expected key count**: ~100-120 valid Usage IDs (not 200+)
- **Invalid Usage patterns**: If seeing 0xF0-0xFF, 0xAE, 0xBB in evidence → check Usage validation
- **Layout matching**: If keys stay in left grid instead of positioning on layout → verify Usage-ID coordinate mapping
- **Evidence format**: Should show `Usage Found: Page=0x07, ID=0x04` (Page 0x07 = Keyboard/Keypad)

## Future Enhancements
- VIA/Vial/QMK Raw HID integration
- Real-time key remapping functionality
- Configuration persistence
- Multi-profile support
- Advanced macro capabilities
- Cross-platform Raw Input alternatives (Linux: evdev, macOS: IOKit)
- Automatic hot-plug detection for keyboard devices