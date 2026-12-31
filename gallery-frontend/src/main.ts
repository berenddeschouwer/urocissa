// This file initializes the Vue 3 application, sets up the router, state management (Pinia), and Vuetify UI framework.
// It is referenced in index.html to bootstrap the app, configures the application with a dark theme, and mounts it to the DOM.

// Importing core dependencies and main component
import { createApp } from 'vue'
import App from '@/components/App.vue'

// Importing router and state management
import router, { prepareInitialNestedHistory } from '@/route/routes'
import { createPinia } from 'pinia'

// Importing global styles and icons
import '@/style/common.scss'
import '@mdi/font/css/materialdesignicons.css'

// Importing Vuetify UI framework and configuration
import { createVuetify } from 'vuetify'

import * as components from 'vuetify/components'
import * as directives from 'vuetify/directives'
import { useConstStore } from '@/store/constStore'
import { setupMainAxiosInterceptor } from '@/axiosInterceptor'

import { rosePineMain, /*rosePineMoon,*/ rosePineDawn } from '@/style/themeRosePine'

setupMainAxiosInterceptor()

// Create Vue application instance
const app = createApp(App)

console.log("app")

// Setup state management (Pinia) early so stores can be used outside components
const pinia = createPinia()
app.use(pinia)

console.log("DEADBEEF: pinia")

// Ensure const store is available and load theme preference before creating Vuetify
const constStore = useConstStore('mainId')
await constStore.loadTheme()

console.log("DEADBEEF: constStore")

// Configure Vuetify and set default theme (use Vuetify's built-in theme palettes)
const vuetify = createVuetify({
  components,
  directives,
  defaults: {
    global: {
      prependGap: 8
    }
  },
  theme: {
    themes: {
      dark: rosePineMain,
      //rosePineMoon,
      light: rosePineDawn,
    },
    // 'light' | 'dark' | 'system'
    defaultTheme: constStore.theme === 'light' ? 'light' : 'dark'
  }
})

console.log("DEADBEEF: vuetify")

// Apply necessary plugins and mount the app
app.use(router)

console.log("DEADBEEF: router done")

app.use(vuetify)

console.log("DEADBEEF: app use vuetify")

await prepareInitialNestedHistory()

console.log("DEADBEEF: got history")

app.config.errorHandler = (err) => console.error(err)
app.mount('#app')

console.log("DEADBEEF: mounted")
