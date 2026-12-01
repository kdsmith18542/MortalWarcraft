import axios from 'axios'
import { useAuthStore } from '../stores/authStore'

const apiClient = axios.create({
  // Production serves the API under /atlas/api (the apex /api/* routes to
  // the profile service); local dev proxies /api to the backend.
  baseURL: (import.meta.env.VITE_API_BASE as string | undefined) || '/api/v1',
  headers: {
    'Content-Type': 'application/json',
  },
})

// Request interceptor to add JWT token
apiClient.interceptors.request.use(
  (config) => {
    const token = useAuthStore.getState().token
    if (token) {
      config.headers.Authorization = `Bearer ${token}`
    }
    return config
  },
  (error) => {
    return Promise.reject(error)
  }
)

// Response interceptor to handle token refresh
apiClient.interceptors.response.use(
  (response) => response,
  async (error) => {
    const originalRequest = error.config

    // If 401 and not already retrying, try to refresh token
    if (error.response?.status === 401 && !originalRequest._retry) {
      originalRequest._retry = true

      try {
        const base = (import.meta.env.VITE_API_BASE as string | undefined) || '/api/v1'
        const response = await axios.post(`${base}/auth/refresh`, {}, {
          headers: {
            Authorization: `Bearer ${useAuthStore.getState().token}`,
          },
        })

        const { token } = response.data
        useAuthStore.getState().login(token, response.data.user)

        originalRequest.headers.Authorization = `Bearer ${token}`
        return apiClient(originalRequest)
      } catch (refreshError) {
        // Refresh failed, logout
        useAuthStore.getState().logout()
        window.location.href = '/login'
        return Promise.reject(refreshError)
      }
    }

    return Promise.reject(error)
  }
)

export default apiClient

