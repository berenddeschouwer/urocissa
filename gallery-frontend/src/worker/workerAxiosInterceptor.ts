import { AxiosInstance, AxiosError, InternalAxiosRequestConfig } from 'axios'
import { errorDisplay } from '@/script/utils/errorDisplay'

export function setupWorkerAxiosInterceptor(
  axiosInstance: AxiosInstance,
  notify: (payload: { text: string; color: 'error' }) => void
) {
  // Request Interceptor
  axiosInstance.interceptors.request.use((config: InternalAxiosRequestConfig) => {
    config.baseURL = import.meta.env.BASE_URL

    return config
  })

  // Response Interceptor
  axiosInstance.interceptors.response.use(
    (response) => response,
    (error: AxiosError) => {
      // Explicitly handling 500 for workers, passing others through
      if (error.response?.status === 500) {
        const errorMessage = errorDisplay(error)
        notify({ text: errorMessage, color: 'error' })
      }
      return Promise.reject(error)
    }
  )
}
