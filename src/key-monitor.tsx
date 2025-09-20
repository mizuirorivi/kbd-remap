import React from "react";
import { createRoot } from "react-dom/client";
import { listen } from "@tauri-apps/api/event";

interface KeyPressEvent {
  key_name: string;
  scan_code?: number;
  usage_id?: number;
  hex_id: string;
  timestamp: number;
  is_unknown: boolean;
  raw_code?: number;
}

function KeyMonitor() {
  const [device, setDevice] = React.useState("読み込み中...");
  const [logs, setLogs] = React.useState<string[]>([]);
  const [totalEvents, setTotalEvents] = React.useState(0);
  const [keydownCount, setKeydownCount] = React.useState(0);
  const [keyupCount, setKeyupCount] = React.useState(0);

  React.useEffect(() => {
    console.log('🚀 KeyMonitor React component mounted');
    console.log('🔍 Tauri API available:', !!(window as any).__TAURI__);
    console.log('🔍 Event API available:', !!(window as any).__TAURI__?.event);
    
    const unsubs: Array<() => void> = [];

    // デバイス情報を受信
    console.log('📡 Attempting to register device_info listener...');
    listen("device_info", (event) => {
      console.log('📱 Device info received:', event.payload);
      console.log('📱 Event object:', JSON.stringify(event, null, 2));
      setDevice(String(event.payload));
    }).then(unsub => {
      console.log('✅ Device info listener registered successfully');
      unsubs.push(unsub);
    }).catch(err => {
      console.error('❌ Failed to register device info listener:', err);
      console.error('❌ Error details:', JSON.stringify(err, null, 2));
    });

    // キーイベントを受信
    console.log('📡 Attempting to register key_events listener...');
    listen("key_events", (event) => {
      const frontendReceiveTime = Date.now();
      console.log('⌨️ [Frontend T1:', new Date(frontendReceiveTime).toISOString(), '] Key events received:', event.payload);
      console.log('⌨️ Event object:', JSON.stringify(event, null, 2));
      
      const events = event.payload as KeyPressEvent[];
      if (Array.isArray(events)) {
        console.log(`📊 Processing ${events.length} key events:`);
        
        events.forEach((keyEvent, index) => {
          console.log(`Event ${index + 1}:`, keyEvent);
          
          const eventTimestamp = keyEvent.timestamp;
          const latency = frontendReceiveTime - eventTimestamp;
          console.log(`⏱️ Event latency: ${latency}ms (Event: ${eventTimestamp}, Frontend: ${frontendReceiveTime})`);
          
          const timestamp = new Date(keyEvent.timestamp).toLocaleTimeString('ja-JP', {
            hour12: false,
            hour: '2-digit',
            minute: '2-digit',
            second: '2-digit'
          });
          
          // キーダウンとキーアップをシミュレート
          const eventTypes = [
            {
              type: 'KEYDOWN',
              color: '#10b981'
            },
            {
              type: 'KEYUP', 
              color: '#f59e0b'
            }
          ];
          
          eventTypes.forEach(eventType => {
            const logEntry = `[${timestamp}] ${eventType.type}: ScanCode=${keyEvent.scan_code ? `0x${keyEvent.scan_code.toString(16).toUpperCase().padStart(2, '0')}` : '0x00'}, Extended=${keyEvent.usage_id && keyEvent.usage_id > 0x80 ? 'Yes' : 'No'}, VirtualKeyCode=${keyEvent.raw_code ? `0x${keyEvent.raw_code.toString(16).toUpperCase().padStart(2, '0')}` : '0x00'} (${keyEvent.key_name})`;
            
            setLogs(prevLogs => {
              const newLogs = [...prevLogs, logEntry];
              // 最新100件のみ保持
              return newLogs.slice(-100);
            });
            
            if (eventType.type === 'KEYDOWN') {
              setKeydownCount(prev => prev + 1);
            } else {
              setKeyupCount(prev => prev + 1);
            }
            
            setTotalEvents(prev => prev + 1);
          });
        });
      } else {
        console.warn('⚠️ Key events payload is not an array:', events);
      }
    }).then(unsub => {
      console.log('✅ Key events listener registered successfully');
      unsubs.push(unsub);
    }).catch(err => {
      console.error('❌ Failed to register key events listener:', err);
      console.error('❌ Error details:', JSON.stringify(err, null, 2));
    });

    return () => {
      console.log('🧹 Cleaning up event listeners');
      unsubs.forEach(unsub => unsub());
    };
  }, []);

  const clearEvents = () => {
    setLogs([]);
    setTotalEvents(0);
    setKeydownCount(0);
    setKeyupCount(0);
  };

  return (
    <div style={{
      fontFamily: "'Segoe UI', Tahoma, Geneva, Verdana, sans-serif",
      background: "linear-gradient(135deg, #1e293b 0%, #334155 100%)",
      color: "#f1f5f9",
      padding: "20px",
      minHeight: "100vh",
      margin: 0
    }}>
      {/* Header */}
      <div style={{
        textAlign: "center",
        marginBottom: "20px",
        paddingBottom: "15px",
        borderBottom: "2px solid #475569"
      }}>
        <h1 style={{
          fontSize: "1.5rem",
          color: "#06b6d4",
          marginBottom: "5px",
          margin: "0 0 5px 0"
        }}>
          🖥️ リアルタイムキー監視
        </h1>
        <div style={{
          fontSize: "0.9rem",
          color: "#94a3b8"
        }}>
          デバイス: {device}
        </div>
      </div>

      {/* Stats */}
      <div style={{
        display: "flex",
        justifyContent: "center",
        gap: "30px",
        marginBottom: "20px",
        fontSize: "0.85rem"
      }}>
        <div style={{
          textAlign: "center",
          padding: "8px 16px",
          background: "rgba(6, 182, 212, 0.1)",
          borderRadius: "6px",
          border: "1px solid #06b6d4"
        }}>
          <div style={{
            fontSize: "1.2rem",
            fontWeight: "bold",
            color: "#06b6d4"
          }}>
            {totalEvents}
          </div>
          <div style={{ color: "#94a3b8", marginTop: "2px" }}>
            総イベント数
          </div>
        </div>
        
        <div style={{
          textAlign: "center",
          padding: "8px 16px",
          background: "rgba(6, 182, 212, 0.1)",
          borderRadius: "6px",
          border: "1px solid #06b6d4"
        }}>
          <div style={{
            fontSize: "1.2rem",
            fontWeight: "bold",
            color: "#06b6d4"
          }}>
            {keydownCount}
          </div>
          <div style={{ color: "#94a3b8", marginTop: "2px" }}>
            KEYDOWN
          </div>
        </div>
        
        <div style={{
          textAlign: "center",
          padding: "8px 16px",
          background: "rgba(6, 182, 212, 0.1)",
          borderRadius: "6px",
          border: "1px solid #06b6d4"
        }}>
          <div style={{
            fontSize: "1.2rem",
            fontWeight: "bold",
            color: "#06b6d4"
          }}>
            {keyupCount}
          </div>
          <div style={{ color: "#94a3b8", marginTop: "2px" }}>
            KEYUP
          </div>
        </div>
      </div>

      {/* Event Log */}
      <div style={{
        background: "#0f172a",
        border: "1px solid #475569",
        borderRadius: "8px",
        height: "calc(100vh - 200px)",
        overflowY: "auto",
        padding: "15px",
        fontFamily: "'Courier New', monospace",
        fontSize: "0.85rem",
        lineHeight: "1.4"
      }}>
        {logs.length === 0 ? (
          <div style={{
            color: "#64748b",
            textAlign: "center",
            marginTop: "50px"
          }}>
            キーを押すとここにイベントが表示されます...
          </div>
        ) : (
          logs.map((log, index) => (
            <div
              key={index}
              style={{
                padding: "4px 0",
                borderBottom: index < logs.length - 1 ? "1px solid #1e293b" : "none",
                color: log.includes('KEYDOWN') ? '#10b981' : '#f59e0b'
              }}
            >
              {log}
            </div>
          ))
        )}
      </div>

      {/* Clear Button */}
      <button
        onClick={clearEvents}
        style={{
          position: "fixed",
          bottom: "20px",
          right: "20px",
          background: "#ef4444",
          color: "white",
          border: "none",
          borderRadius: "6px",
          padding: "10px 16px",
          cursor: "pointer",
          fontSize: "0.85rem",
          boxShadow: "0 2px 8px rgba(0, 0, 0, 0.2)",
          transition: "all 0.2s ease"
        }}
        onMouseOver={(e) => {
          e.currentTarget.style.background = "#dc2626";
          e.currentTarget.style.transform = "translateY(-1px)";
        }}
        onMouseOut={(e) => {
          e.currentTarget.style.background = "#ef4444";
          e.currentTarget.style.transform = "translateY(0)";
        }}
      >
        🗑️ クリア
      </button>
    </div>
  );
}

// React アプリを初期化
const rootElement = document.getElementById("root");
if (rootElement) {
  console.log('🔄 Initializing React KeyMonitor app');
  const root = createRoot(rootElement);
  root.render(<KeyMonitor />);
} else {
  console.error('❌ Root element not found');
}