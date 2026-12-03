import axios from 'axios'
import { useAuthStore } from '../stores/authStore'

// Production serves the Atlas under /atlas/, including its API at
// /atlas/api/v1 (nginx rewrites it to the backend). Local dev proxies /api.
const defaultBase = import.meta.env.PROD ? '/atlas/api/v1' : '/api/v1'
const API_BASE = (import.meta.env.VITE_API_BASE as string | undefined) || defaultBase

const apiClient = axios.create({
  baseURL: API_BASE,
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
        const response = await axios.post(`${API_BASE}/auth/refresh`, {}, {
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
        window.location.href = `${import.meta.env.BASE_URL}login`
        return Promise.reject(refreshError)
      }
    }

    return Promise.reject(error)
  }
)

export default apiClient
