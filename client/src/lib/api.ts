// lib/api.ts

import { 
  LoginRequest, 
  RegisterRequest, 
  AuthResponse,
  Server,
  CreateServerRequest,
  UpdateServerRequest,
  JoinServerRequest,
  Channel,
  CreateChannelRequest,
  UpdateChannelRequest,
  Member,
  UpdateMemberRequest,
  Message,
  CreateMessageRequest,
  ApiResponse,
} from './types';
import { getAuthToken, setAuthToken, logout } from './auth';
import { ApiException } from './errors';

// ============================================
// CONFIGURATION
// ============================================

const API_BASE_URL = process.env.NEXT_PUBLIC_API_URL || 'http://localhost:8000';

// ============================================
// HTTP CLIENT
// ============================================

class ApiClient {
  private baseUrl: string;

  constructor(baseUrl: string) {
    this.baseUrl = baseUrl;
  }

  private getHeaders(): HeadersInit {
    const headers: HeadersInit = {
      'Content-Type': 'application/json',
    };

    const token = getAuthToken();
    if (token) {
      headers['Authorization'] = `Bearer ${token}`;
    }

    return headers;
  }

  private async handleResponse<T>(response: Response): Promise<T> {
    if (!response.ok) {
      // Handle 401 (Unauthorized) - Token expired
      if (response.status === 401) {
        logout();
        window.location.href = '/login';
        throw new ApiException({
          code: 'INVALID_TOKEN',
          message: 'Session expirée',
        });
      }

      // Try to parse error from response
      try {
        const errorData = await response.json();
        throw new ApiException(errorData);
      } catch {
        throw new ApiException({
          code: `HTTP_${response.status}`,
          message: response.statusText || 'Une erreur est survenue',
        });
      }
    }

    // Handle 204 No Content
    if (response.status === 204) {
      return {} as T;
    }

    return response.json();
  }

  async get<T>(endpoint: string): Promise<T> {
    const response = await fetch(`${this.baseUrl}${endpoint}`, {
      method: 'GET',
      headers: this.getHeaders(),
    });
    return this.handleResponse<T>(response);
  }

  async post<T>(endpoint: string, data?: unknown): Promise<T> {
    const response = await fetch(`${this.baseUrl}${endpoint}`, {
      method: 'POST',
      headers: this.getHeaders(),
      body: data ? JSON.stringify(data) : undefined,
    });
    return this.handleResponse<T>(response);
  }

  async put<T>(endpoint: string, data?: unknown): Promise<T> {
    const response = await fetch(`${this.baseUrl}${endpoint}`, {
      method: 'PUT',
      headers: this.getHeaders(),
      body: data ? JSON.stringify(data) : undefined,
    });
    return this.handleResponse<T>(response);
  }

  async delete<T>(endpoint: string): Promise<T> {
    const response = await fetch(`${this.baseUrl}${endpoint}`, {
      method: 'DELETE',
      headers: this.getHeaders(),
    });
    return this.handleResponse<T>(response);
  }
}

const client = new ApiClient(API_BASE_URL);

// ============================================
// AUTH API
// ============================================

export const authApi = {
  /**
   * POST /auth/signup
   * Créer un nouveau compte utilisateur
   */
  async register(data: RegisterRequest): Promise<AuthResponse> {
    const response = await client.post<AuthResponse>('/auth/signup', data);
    setAuthToken(response.token);
    return response;
  },

  /**
   * POST /auth/login
   * Se connecter avec email/password
   */
  async login(data: LoginRequest): Promise<AuthResponse> {
    const response = await client.post<AuthResponse>('/auth/login', data);
    setAuthToken(response.token);
    return response;
  },

  /**
   * POST /auth/logout
   * Se déconnecter (invalider le token)
   */
  async logout(): Promise<void> {
    try {
      await client.post('/auth/logout');
    } finally {
      logout(); // Clear local storage
    }
  },

  /**
   * GET /me
   * Récupérer les infos de l'utilisateur courant
   */
  async getCurrentUser(): Promise<AuthResponse['user']> {
    return client.get('/me');
  },
};

// ============================================
// SERVERS API
// ============================================

export const serversApi = {
  /**
   * GET /servers
   * Lister tous les serveurs de l'utilisateur
   */
  async getServers(): Promise<Server[]> {
    return client.get('/servers');
  },

  /**
   * GET /servers/:id
   * Récupérer les détails d'un serveur
   */
  async getServer(id: string): Promise<Server> {
    return client.get(`/servers/${id}`);
  },

  /**
   * POST /servers
   * Créer un nouveau serveur
   */
  async createServer(data: CreateServerRequest): Promise<Server> {
    return client.post('/servers', data);
  },

  /**
   * PUT /servers/:id
   * Mettre à jour un serveur
   */
  async updateServer(id: string, data: UpdateServerRequest): Promise<Server> {
    return client.put(`/servers/${id}`, data);
  },

  /**
   * DELETE /servers/:id
   * Supprimer un serveur (Owner uniquement)
   */
  async deleteServer(id: string): Promise<void> {
    return client.delete(`/servers/${id}`);
  },

  /**
   * POST /servers/:id/join
   * Rejoindre un serveur avec un code d'invitation
   */
  async joinServer(id: string, data: JoinServerRequest): Promise<void> {
    return client.post(`/servers/${id}/join`, data);
  },

  /**
   * DELETE /servers/:id/leave
   * Quitter un serveur (sauf Owner)
   */
  async leaveServer(id: string): Promise<void> {
    return client.delete(`/servers/${id}/leave`);
  },

  /**
   * GET /servers/:id/members
   * Lister les membres d'un serveur
   */
  async getMembers(serverId: string): Promise<Member[]> {
    return client.get(`/servers/${serverId}/members`);
  },

  /**
   * PUT /servers/:serverId/members/:userId
   * Mettre à jour le rôle d'un membre (Admin/Owner uniquement)
   */
  async updateMember(serverId: string, userId: string, data: UpdateMemberRequest): Promise<Member> {
    return client.put(`/servers/${serverId}/members/${userId}`, data);
  },
};

// ============================================
// CHANNELS API
// ============================================

export const channelsApi = {
  /**
   * GET /servers/:serverId/channels
   * Lister les channels d'un serveur
   */
  async getChannels(serverId: string): Promise<Channel[]> {
    return client.get(`/servers/${serverId}/channels`);
  },

  /**
   * GET /channels/:id
   * Récupérer les détails d'un channel
   */
  async getChannel(id: string): Promise<Channel> {
    return client.get(`/channels/${id}`);
  },

  /**
   * POST /servers/:serverId/channels
   * Créer un nouveau channel (Admin uniquement)
   */
  async createChannel(serverId: string, data: CreateChannelRequest): Promise<Channel> {
    return client.post(`/servers/${serverId}/channels`, data);
  },

  /**
   * PUT /channels/:id
   * Mettre à jour un channel (Admin uniquement)
   */
  async updateChannel(id: string, data: UpdateChannelRequest): Promise<Channel> {
    return client.put(`/channels/${id}`, data);
  },

  /**
   * DELETE /channels/:id
   * Supprimer un channel (Admin uniquement)
   */
  async deleteChannel(id: string): Promise<void> {
    return client.delete(`/channels/${id}`);
  },
};

// ============================================
// MESSAGES API
// ============================================

export const messagesApi = {
  /**
   * GET /channels/:channelId/messages
   * Récupérer l'historique des messages d'un channel
   */
  async getMessages(channelId: string, limit = 50): Promise<Message[]> {
    return client.get(`/channels/${channelId}/messages?limit=${limit}`);
  },

  /**
   * POST /channels/:channelId/messages
   * Envoyer un nouveau message
   */
  async sendMessage(channelId: string, data: CreateMessageRequest): Promise<Message> {
    return client.post(`/channels/${channelId}/messages`, data);
  },

  /**
   * DELETE /messages/:id
   * Supprimer son propre message (ou Admin)
   */
  async deleteMessage(id: string): Promise<void> {
    return client.delete(`/messages/${id}`);
  },
};

// ============================================
// EXPORT ALL
// ============================================

export const api = {
  auth: authApi,
  servers: serversApi,
  channels: channelsApi,
  messages: messagesApi,
};

export default api;