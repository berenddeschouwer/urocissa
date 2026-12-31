//import { AxiosInstance, AxiosError } from 'axios'
import { AxiosInstance, AxiosError, InternalAxiosRequestConfig } from 'axios'
import { errorDisplay } from '@/script/utils/errorDisplay'

export function setupWorkerAxiosResponseInterceptor(
  axiosInstance: AxiosInstance,
  notify: (payload: { text: string; color: 'error' }) => void,
) {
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

export function setupWorkerAxiosRequestInterceptor(
  axiosInstance: AxiosInstance,
  base_url: String,
) {
  // Request Interceptor
  axiosInstance.interceptors.request.use((config: InternalAxiosRequestConfig) => {
    const old_url = config.url ?? "/"
    //console.log("worker axios: Old url: ", old_url);
    //const base_url = document.documentElement.dataset.baseUrl ?? ""
    //config.url = base_url + old_url
    //console.log(config.url)
  //  const old_url = config.url
  //  console.log("worker axios: Old url: ", old_url)
  //  const base_url = document.documentElement.dataset.baseUrl ?? "/"
  //  console.log("worker axios: base url: ", base_url)
    const new_url = base_url + old_url
  //  console.log("worker axios: new url: ", new_url)
    config.url = new_url.replace("//", "/")
  //  console.log("worker axios: final url: ", config.url)

    return config
  })
}
