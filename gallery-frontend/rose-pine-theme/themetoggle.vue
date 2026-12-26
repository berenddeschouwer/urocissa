<script setup lang="ts">
import { useRosePineTheme } from '@/composables/useRosePineTheme'

const { isDark, toggleLightDark, setTheme } = useRosePineTheme('rosePineMain')
</script>

<template>
  <!-- Simple Light / Dark toggle -->
  <v-btn
    :icon="isDark ? 'mdi-weather-sunny' : 'mdi-weather-night'"
    variant="text"
    color="primary"
    aria-label="Toggle Rosé Pine theme"
    @click="toggleLightDark"
  />

  <!-- Optional: 3-way selector (Main / Moon / Dawn) -->
  <v-btn-toggle mandatory variant="outlined" density="compact">
    <v-btn size="small" @click="setTheme('rosePineMain')">Main</v-btn>
    <v-btn size="small" @click="setTheme('rosePineMoon')">Moon</v-btn>
    <v-btn size="small" @click="setTheme('rosePineDawn')">Dawn</v-btn>
  </v-btn-toggle>
</template>

