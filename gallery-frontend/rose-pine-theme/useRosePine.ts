import { computed, watchEffect } from 'vue'
import { useTheme } from 'vuetify'

export type RosePineThemeName = 'rosePineMain' | 'rosePineMoon' | 'rosePineDawn'

const STORAGE_KEY = 'rose-pine-theme'

export function useRosePineTheme(preferredDark: 'rosePineMain' | 'rosePineMoon' = 'rosePineMain') {
  const theme = useTheme()

  // Initialize from localStorage or system preference
  const saved = localStorage.getItem(STORAGE_KEY) as RosePineThemeName | null
  if (saved && ['rosePineMain', 'rosePineMoon', 'rosePineDawn'].includes(saved)) {
    theme.global.name.value = saved
  } else {
    const prefersDark = window.matchMedia('(prefers-color-scheme: dark)').matches
    theme.global.name.value = prefersDark ? preferredDark : 'rosePineDawn'
  }

  watchEffect(() => {
    localStorage.setItem(STORAGE_KEY, theme.global.name.value)
  })

  const isDark = computed(() => theme.global.current.value.dark)

  function toggleLightDark() {
    theme.global.name.value = isDark.value ? 'rosePineDawn' : preferredDark
  }

  function setTheme(name: RosePineThemeName) {
    theme.global.name.value = name
  }

  return {
    themeName: theme.global.name,
    isDark,
    toggleLightDark,
    setTheme,
  }
}

