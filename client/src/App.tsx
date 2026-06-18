import { useState, useEffect, useCallback, useRef } from 'react';
import './App.css';
import type { Message, ConnectionStatus } from './types';

// Configuration - Uses environment variables or defaults
// For Docker: API calls go through nginx proxy at /api and /ws
// For local dev: Direct connection to backend
const WS_URL = import.meta.env.VITE_WS_URL || 'ws://localhost:3000/ws';
const API_BASE_URL = import.meta.env.VITE_API_URL || 'http://localhost:3000';

interface MessageWithTiming extends Message {
  receivedAt?: Date;
}

function App() {
  const [messages, setMessages] = useState<MessageWithTiming[]>([]);
  const [username, setUsername] = useState('');
  const [content, setContent] = useState('');
  const [isSending, setIsSending] = useState(false);
  const [status, setStatus] = useState<ConnectionStatus>({
    connected: false,
    statusText: 'Connecting...',
    connectionInfo: '',
  });
  const [notification, setNotification] = useState<{ text: string; type: 'success' | 'error' } | null>(null);

  const wsRef = useRef<WebSocket | null>(null);
  const messagesListRef = useRef<HTMLDivElement>(null);

  // Show notification
  const showNotification = useCallback((text: string, type: 'success' | 'error' = 'success') => {
    setNotification({ text, type });
    setTimeout(() => setNotification(null), 3000);
  }, []);

  // Connect to WebSocket
  const connectWebSocket = useCallback(() => {
    const ws = new WebSocket(WS_URL);
    wsRef.current = ws;

    ws.onopen = () => {
      setStatus({
        connected: true,
        statusText: 'Connected',
        connectionInfo: `WebSocket: ${WS_URL}`,
      });
      showNotification('Connected to real-time updates!', 'success');
    };

    ws.onclose = () => {
      setStatus({
        connected: false,
        statusText: 'Disconnected',
        connectionInfo: 'Reconnecting in 3 seconds...',
      });
      setTimeout(connectWebSocket, 3000);
    };

    ws.onerror = () => {
      showNotification('Connection error', 'error');
    };

    ws.onmessage = (event) => {
      try {
        const data = JSON.parse(event.data);
        if (data.id && data.content) {
          // Store the received timestamp
          const receivedAt = new Date();
          
          setMessages((prev) => {
            // Check if message already exists
            const exists = prev.some((m) => m.id === data.id);
            if (exists) return prev;

            return [{ ...data, receivedAt }, ...prev];
          });
          
          showNotification(`New message from ${data.username}!`, 'success');
        } else {
          console.log('System message:', event.data);
        }
      } catch (e) {
        console.log('Received:', event.data);
      }
    };
  }, [showNotification]);

  // Load existing messages
  const loadMessages = useCallback(async () => {
    try {
      const response = await fetch(`${API_BASE_URL}/`);
      if (response.ok) {
        const data = await response.json();
        setMessages(data);
      }
    } catch (error) {
      console.error('Error loading messages:', error);
      showNotification('Failed to load messages', 'error');
    }
  }, [showNotification]);

  // Initialize
  useEffect(() => {
    connectWebSocket();
    loadMessages();

    return () => {
      wsRef.current?.close();
    };
  }, [connectWebSocket, loadMessages]);

  // Scroll to top when new messages arrive
  useEffect(() => {
    if (messagesListRef.current) {
      messagesListRef.current.scrollTop = 0;
    }
  }, [messages]);

  // Send message
  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();

    if (!username.trim() || !content.trim()) return;

    setIsSending(true);

    try {
      const response = await fetch(`${API_BASE_URL}/`, {
        method: 'POST',
        headers: {
          'Content-Type': 'application/json',
        },
        body: JSON.stringify({ username: username.trim(), content: content.trim() }),
      });

      if (response.ok) {
        setContent('');
        setUsername('');
        showNotification('Message sent!', 'success');
      } else {
        throw new Error('Failed to send message');
      }
    } catch (error) {
      console.error('Error sending message:', error);
      showNotification('Failed to send message', 'error');
    } finally {
      setIsSending(false);
    }
  };

  // Format time (short)
  const formatTime = (isoString: string | Date) => {
    const date = isoString instanceof Date ? isoString : new Date(isoString);
    return date.toLocaleString('en-US', {
      month: 'short',
      day: 'numeric',
      hour: '2-digit',
      minute: '2-digit',
    });
  };

  // Format time (full with seconds)
  const formatTimeFull = (date: Date) => {
    return date.toLocaleString('en-US', {
      month: 'short',
      day: 'numeric',
      year: 'numeric',
      hour: '2-digit',
      minute: '2-digit',
      second: '2-digit',
    });
  };

  // Get latency class based on milliseconds
  const getLatencyClass = (ms: number) => {
    if (ms < 100) return '';
    if (ms < 500) return 'slow';
    return 'very-slow';
  };

  // Format latency
  const formatLatency = (ms: number) => {
    if (ms < 1000) {
      return `${Math.round(ms)}ms`;
    }
    return `${(ms / 1000).toFixed(1)}s`;
  };

  // Escape HTML
  const escapeHtml = (text: string) => {
    const div = document.createElement('div');
    div.textContent = text;
    return div.innerHTML;
  };

  return (
    <div className="container">
      <h1>💬 Real-Time Message API</h1>

      <div className="status-bar">
        <div className="status-indicator">
          <div className={`status-dot ${status.connected ? 'connected' : ''}`}></div>
          <span>{status.statusText}</span>
        </div>
        <div className="connection-info">{status.connectionInfo}</div>
      </div>

      <form className="message-form" onSubmit={handleSubmit}>
        <div className="form-group">
          <label htmlFor="username">Username</label>
          <input
            type="text"
            id="username"
            value={username}
            onChange={(e) => setUsername(e.target.value)}
            placeholder="Enter your username"
            required
            maxLength={50}
            disabled={isSending}
          />
        </div>
        <div className="form-group">
          <label htmlFor="content">Message</label>
          <textarea
            id="content"
            value={content}
            onChange={(e) => setContent(e.target.value)}
            placeholder="Write your message..."
            required
            maxLength={500}
            disabled={isSending}
          />
        </div>
        <button type="submit" disabled={isSending}>
          {isSending ? 'Sending...' : '🚀 Send Message'}
        </button>
      </form>

      <div className="messages-container">
        <div className="messages-header">
          📨 Messages <span>({messages.length})</span>
        </div>
        <div className="messages-list" ref={messagesListRef}>
          {messages.length === 0 ? (
            <div className="empty-state">
              <div className="empty-state-icon">💭</div>
              <p>
                No messages yet.
                <br />
                Be the first to send one!
              </p>
            </div>
          ) : (
            messages.map((msg) => {
              const createdAt = new Date(msg.created_at);
              const latency = msg.receivedAt ? msg.receivedAt.getTime() - createdAt.getTime() : null;
              const latencyClass = latency !== null ? getLatencyClass(latency) : '';

              return (
                <div key={msg.id} className="message">
                  <div className="message-header">
                    <span className="message-username">{escapeHtml(msg.username)}</span>
                    <span className="message-time">
                      <span>📅 {formatTime(msg.created_at)}</span>
                      {latency !== null && (
                        <>
                          <span className={`message-latency ${latencyClass}`} title="Time from creation to received">
                            ⚡ {formatLatency(latency)}
                          </span>
                          <span className="message-received-time" title="Received at">
                            🕐 {formatTime(msg.receivedAt!)}
                          </span>
                        </>
                      )}
                    </span>
                  </div>
                  <div className="message-content">{escapeHtml(msg.content)}</div>
                  {latency !== null && (
                    <div className="message-timing">
                      Created: {formatTimeFull(createdAt)} → Received: {formatTimeFull(msg.receivedAt!)} (
                      {formatLatency(latency)} delay)
                    </div>
                  )}
                </div>
              );
            })
          )}
        </div>
      </div>

      {notification && (
        <div className={`notification ${notification.type} show`}>{notification.text}</div>
      )}
    </div>
  );
}

export default App;
