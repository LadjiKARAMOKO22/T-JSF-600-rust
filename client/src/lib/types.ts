// lib/types.ts

// ============================================
// AUTH TYPES
// ============================================

export interface User {
  id: string;
  username: string;
  email: string;
  createdAt: string;
}

export interface LoginRequest {
  email: string;
  password: string;
}

export interface RegisterRequest {
  username: string;
  email: string;
  password: string;
}

export interface AuthResponse {
  user: User;
  token: string;
}

// ============================================
// SERVER TYPES
// ============================================

export interface Server {
  id: string;
  name: string;
  description?: string;
  icon: string;
  ownerId: string;
  inviteCode: string;
  createdAt: string;
  memberCount: number;
}

export interface CreateServerRequest {
  name: string;
  description?: string;
}

export interface UpdateServerRequest {
  name?: string;
  description?: string;
}

export interface JoinServerRequest {
  inviteCode: string;
}

// ============================================
// CHANNEL TYPES
// ============================================

export interface Channel {
  id: string;
  name: string;
  serverId: string;
  createdAt: string;
}

export interface CreateChannelRequest {
  name: string;
  serverId: string;
}

export interface UpdateChannelRequest {
  name?: string;
}

// ============================================
// MEMBER TYPES
// ============================================

export type MemberRole = 'owner' | 'admin' | 'member';

export interface Member {
  id: string;
  userId: string;
  serverId: string;
  username: string;
  role: MemberRole;
  online: boolean;
  joinedAt: string;
}

export interface UpdateMemberRequest {
  role: MemberRole;
}

// ============================================
// MESSAGE TYPES
// ============================================

export interface Message {
  id: string;
  channelId: string;
  userId: string;
  username: string;
  content: string;
  timestamp: string;
  createdAt: string;
}

export interface CreateMessageRequest {
  content: string;
}

// ============================================
// WEBSOCKET EVENT TYPES
// ============================================

export interface WSNewMessageEvent {
  type: 'new_message';
  data: Message;
}

export interface WSUserOnlineEvent {
  type: 'user_online';
  data: {
    userId: string;
    serverId: string;
  };
}

export interface WSUserOfflineEvent {
  type: 'user_offline';
  data: {
    userId: string;
    serverId: string;
  };
}

export interface WSUserTypingEvent {
  type: 'user_typing';
  data: {
    userId: string;
    username: string;
    channelId: string;
  };
}

export type WSEvent = 
  | WSNewMessageEvent 
  | WSUserOnlineEvent 
  | WSUserOfflineEvent 
  | WSUserTypingEvent;

// ============================================
// API ERROR TYPES
// ============================================

export interface ApiError {
  code: string;
  message: string;
  details?: Record<string, unknown>;
}

export interface ApiResponse<T> {
  data?: T;
  error?: ApiError;
}