<template>
  <v-list-item>
    <template #prepend>
      <v-avatar>
        <!-- maybe mdi-camera / mdi-face / mdi-ghost / mdi-account -->
        <v-icon>{{ props.artist ? 'mdi-face' : 'mdi-ghost' }}</v-icon>
      </v-avatar>
    </template>
    <v-list-item-title :class="metadataTextClass">
      {{ props.artist ?? '' }}
    </v-list-item-title>
  </v-list-item>
</template>

<script setup lang="ts">
import { useMetadataItemLayout } from './useMetadataItemLayout'

const props = defineProps<{
  artist: string | null
}>()

const { metadataTextClass } = useMetadataItemLayout()
</script>
