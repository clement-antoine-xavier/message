export interface Message {
  id: string;
  username: string;
  content: string;
  created_at: string;
}

export interface CreateMessageRequest {
  username: string;
  content: string;
}

export interface ConnectionStatus {
  connected: boolean;
  statusText: string;
  connectionInfo: string;
}
